import { Link } from "react-router";

export function PaginaPrivacidade() {
    return (
        <article className="flex flex-col gap-6 text-md text-secondary">
            <header className="flex flex-col gap-2">
                <p className="font-mono text-sm text-brand-700">// privacidade</p>
                <h1 className="font-display text-display-xs font-semibold text-primary">Política de Privacidade</h1>
            </header>
            <Secao titulo="O que guardamos">
                Seu e-mail, a senha (somente um hash irreversível) e o conteúdo que você cria no app: roadmap, notas, entrevistas e portfólio.
            </Secao>
            <Secao titulo="Sua chave de IA">
                Você usa a sua própria chave de um provedor de IA. Ela fica guardada cifrada, nunca aparece em logs nem volta para a tela, e só é usada nas
                chamadas que você pede.
            </Secao>
            <Secao titulo="O que é enviado ao provedor de IA">
                Apenas o necessário para cada funcionalidade, usando a sua chave. Os termos do provedor que você escolheu se aplicam a esses envios.
            </Secao>
            <Secao titulo="O que não fazemos">
                Não usamos seus dados para treinar modelos, não vendemos nem compartilhamos com terceiros. Se houver estatísticas de uso, elas não incluem o
                conteúdo das suas notas nem dos seus prompts.
            </Secao>
            <Secao titulo="Seus direitos (LGPD)">
                Você pode exportar todos os seus dados em JSON e excluir a conta, o que apaga tudo o que está ligado a ela.
            </Secao>
            <Link to="/criar-conta" className="font-semibold text-brand-700 hover:underline">
                Voltar ao cadastro
            </Link>
        </article>
    );
}

type PropsSecao = {
    titulo: string;
    children: string;
};

function Secao({ titulo, children }: PropsSecao) {
    return (
        <section className="flex flex-col gap-1">
            <h2 className="text-lg font-semibold text-primary">{titulo}</h2>
            <p>{children}</p>
        </section>
    );
}
