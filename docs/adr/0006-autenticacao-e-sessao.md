# ADR-0006 — Autenticação e sessão

- Status: Aceita
- Data: 2026-12-17
- Requisitos relacionados: RF-01, RNF-16, RNF-09 ([plano RF-01](../plans/RF-01.md))

## Contexto

O RF-01 pede cadastro e login com e-mail e senha (login social ficou fora do MVP), bloqueio após 5 falhas em 15 minutos e 401 em toda rota autenticada sem sessão. O RNF-16 pede cookies `HttpOnly`, `Secure` e `SameSite=Lax` e proteção contra CSRF. Falta decidir o formato da sessão, o hash da senha, o bloqueio e a proteção CSRF.

## Opções consideradas

**Sessão**
1. Token aleatório num cookie, com a sessão guardada no Postgres.
2. JWT assinado num cookie, sem estado no servidor.

**Hash de senha:** Argon2id ou bcrypt.

**Bloqueio de login:** por e-mail, por IP ou pelos dois.

**CSRF:** token CSRF em cada formulário, ou `SameSite=Lax` com conferência do cabeçalho `Origin`.

## Decisão

**Sessão no servidor (opção 1).**
- Token de 32 bytes aleatórios (gerador criptográfico do sistema), enviado ao navegador em base64url no cookie `sessao`.
- O banco guarda só o **SHA-256 do token** (tabela `sessions`, [04 §2.17](../04-DATA-MODEL.md)). Quem ler o banco não consegue usar as sessões.
- **Validade renovável:** a sessão expira depois de 24 horas sem uso (`SESSION_TTL_HOURS`). Cada requisição autenticada empurra o vencimento para agora + 24 horas e reenvia o cookie com o `Max-Age` novo.
- Para não gravar no banco a cada requisição, a renovação só acontece quando já passou mais de 1 hora desde a última.
- **Limite absoluto:** mesmo em uso contínuo, a sessão acaba 30 dias depois do login (`SESSION_MAX_DAYS`), e é preciso entrar de novo. Isso limita o estrago de um cookie roubado.
- Cookie: `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`, sem `Domain`, com `Max-Age` igual à validade.
- Sair apaga a sessão no banco e expira o cookie. Sessões vencidas são apagadas no próximo login do mesmo usuário.
- Sem refresh token: com a sessão no servidor, o cookie é a única credencial e expirar ou revogar é apagar uma linha.
- JWT foi descartado: não dá para revogar antes de expirar (sair, trocar senha, excluir conta) sem criar uma lista de revogação, e o app não precisa de autenticação sem estado.

**Senha com Argon2id**, crate `argon2`, parâmetros mínimos recomendados pela OWASP (19 MiB de memória, 2 iterações, paralelismo 1), salvo no formato PHC (o próprio texto do hash carrega algoritmo e parâmetros). Senha de 10 a 128 caracteres; o limite superior evita hashes caros de propósito. A senha nunca é logada nem devolvida (CA-01.2).

**Login sem revelar contas:**
- E-mail inexistente e senha errada retornam a mesma resposta (`401 invalid_credentials`).
- Para e-mail inexistente, a API ainda calcula um Argon2id contra um hash fixo, para que o tempo de resposta não denuncie se a conta existe.
- Cadastro com e-mail já usado responde `409 email_in_use`. Isso revela que o e-mail tem conta, mas o RF-01 exige essa mensagem; o bloqueio limita o uso disso para descobrir contas.

**Bloqueio por e-mail:**
- Tabela `login_throttles` ([04 §2.18](../04-DATA-MODEL.md)), chaveada pelo SHA-256 do e-mail normalizado, valendo também para e-mails sem conta.
- A 5ª falha dentro de 15 minutos bloqueia o e-mail por 15 minutos. Durante o bloqueio, qualquer tentativa responde `429 login_blocked`, sem conferir a senha.
- Login com sucesso zera a contagem.
- Bloqueio por IP fica fora do MVP (entra com o rate limiting geral do RNF-16).

**CSRF com `SameSite=Lax` e `Origin`:**
- `SameSite=Lax` impede que outro site envie o cookie em `POST`, `PUT`, `PATCH` e `DELETE`.
- Um middleware recusa com `403 forbidden_origin` toda requisição desses métodos cujo cabeçalho `Origin` não seja igual a `CORS_ALLOWED_ORIGIN`. Requisição sem `Origin` também é recusada.
- A API só aceita corpo `application/json`, o que obriga o navegador a fazer preflight de CORS em chamadas de outra origem.
- Sem token CSRF: com as duas camadas acima ele não acrescenta proteção relevante e complicaria o frontend.

**Endpoints**

| Método e caminho | Sucesso | Erros |
|---|---|---|
| `POST /auth/signup` | `201`, cria a conta e a sessão, define o cookie | `400 validation_error`, `409 email_in_use` |
| `POST /auth/login` | `200`, cria a sessão, define o cookie | `400 validation_error`, `401 invalid_credentials`, `429 login_blocked` |
| `POST /auth/logout` | `204`, apaga a sessão, expira o cookie | `401 unauthenticated` |
| `GET /auth/me` | `200 { id, email }` | `401 unauthenticated` |

Corpos: cadastro recebe `{ email, password, acceptPrivacy, confirmAdult }`; login recebe `{ email, password }`. Cadastro e login devolvem `{ id, email }`.

Cadastro e login não usam `Idempotency-Key`, porque ainda não existe usuário para guardar a chave ([10 §6](../10-PRACTICES.md)). O frontend chama a API com `credentials: "include"`, e a API responde CORS com `Access-Control-Allow-Credentials: true` só para `CORS_ALLOWED_ORIGIN`.

## Consequências

**Positivas**
- Sessão revogável a qualquer momento, inclusive na exclusão de conta (RF-11, por cascata).
- Token roubado do banco não serve para nada; o token do navegador não é legível por JavaScript.
- Não há segredo de assinatura para guardar e rotacionar: a variável `SESSION_SECRET` deixa de existir.

**Negativas / riscos**
- Uma consulta ao banco por requisição autenticada, para validar a sessão. Aceitável no volume do MVP; um cache pode entrar depois.
- O bloqueio por e-mail permite que alguém bloqueie o login de outra pessoa por 15 minutos errando a senha dela de propósito. Aceito no MVP; mitigado depois com bloqueio por IP.
- Navegadores aceitam cookie `Secure` em `http://localhost`, mas não em outros hosts sem HTTPS. Ambientes de teste fora do localhost precisam de HTTPS.
- Frontend (`:5173`) e API (`:8080`) em portas diferentes exigem CORS com credenciais configurado certo; erro de configuração aparece como "não autenticado" no navegador.
