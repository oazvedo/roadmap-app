type PropsAvisoErro = {
    mensagem: string;
};

export function AvisoErro({ mensagem }: PropsAvisoErro) {
    return (
        <p role="alert" className="rounded-lg border border-error_subtle bg-error-primary px-4 py-3 text-sm text-error-primary">
            {mensagem}
        </p>
    );
}
