type PropsAvisoErro = {
    mensagem: string;
};

export function AvisoErro({ mensagem }: PropsAvisoErro) {
    return (
        <p role="alert" className="rounded-2xl border-[1.5px] border-error bg-primary px-4 py-3 text-md text-error-primary">
            {mensagem}
        </p>
    );
}
