# ADR-0003 — Criptografia da chave BYOK

- Status: Aceita
- Data: 2026-12-19
- Requisitos relacionados: RF-02, RNF-01 a RNF-04 ([plano RF-02](../plans/RF-02.md))

## Contexto

O RF-02 guarda a chave de API de LLM de cada pessoa. O RNF-01 já fixa AES-256-GCM com envelope encryption (DEK por chave, KEK mestra, AAD com `user_id` e `provider`). Falta decidir onde a KEK mora, qual biblioteca cifra, como a chave circula em memória e como a KEK é rotacionada.

## Opções consideradas

**Onde guardar a KEK**
1. Variável de ambiente (`KEK_BASE64`), já prevista no `.env.example`.
2. Secret manager ou KMS do provedor de hospedagem.

**Biblioteca:** `aes-gcm` (RustCrypto, em Rust puro) ou `ring`.

## Decisão

- **KEK em variável de ambiente no MVP (opção 1).** 32 bytes em base64 em `KEK_BASE64`, com `KEK_VERSION`. A API **não sobe** se a variável faltar, não decodificar ou não tiver 32 bytes. Nunca reaproveitar entre ambientes. Troca para secret manager ou KMS fica para o deploy (RNF-16), sem mudar o formato no banco: só muda quem fornece a KEK.
- **`aes-gcm`** (RustCrypto) para a chave e para a DEK, com nonce de 96 bits sorteado por `getrandom` a cada operação. DEK de 256 bits nova por chave salva.
- **AAD** da chave de API: `user_id` + `provider`. A DEK também leva `user_id` + `provider` como AAD, para que nenhuma das duas peças seja reaproveitada em outro registro.
- **Em memória:** a chave de API é um tipo `ChaveApi` sem `Debug` nem `Display`, com `zeroize` ao descartar. A descriptografia acontece só no servidor, no momento da chamada ao provedor, e o valor nunca é guardado em cache.
- **Rotação da KEK:** `kek_version` em cada registro. O MVP aceita uma KEK por vez (a da versão atual); registro com versão diferente da configurada falha com erro interno claro. O job que reembrulha DEKs e a lista de KEKs antigas entram quando a primeira rotação for necessária.
- **Rotação da chave pela pessoa:** a linha antiga é apagada e uma nova é inserida na mesma transação, com nova DEK, sem sobras da chave antiga.

## Consequências

**Positivas**
- Sem serviço externo para rodar localmente nem no CI.
- Banco vazado sozinho não revela nenhuma chave; é preciso também a KEK.
- O formato do registro já comporta KMS e rotação.

**Negativas**
- Quem tem acesso ao ambiente da API tem a KEK. Aceito no MVP; o deploy deve usar um secret manager.
- Perder a KEK torna todas as chaves salvas irrecuperáveis. As pessoas teriam de cadastrar a chave de novo. O backup da KEK é responsabilidade de quem faz o deploy.
