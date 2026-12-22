const INICIO_DE_FRASE = /^(eu )?(hoje )?(sou|estou como|trabalho como|atuo como|quero ser|quero virar|quero me tornar) (um |uma )?/i;
const FIM_DO_CARGO = /[,;:(\n]|\.\s|\s[-–—]\s|\s(com|há)\s|(?<!^tenho)\s\d+\s+anos?/i;

/** Só o cargo, sem o que a pessoa contou a mais na conversa. Quando não dá para separar, devolve o texto como veio. */
export function resumirCargo(texto: string): string {
    const original = texto.trim();
    const semInicio = original.replace(INICIO_DE_FRASE, "");
    const cargo = semInicio.split(FIM_DO_CARGO, 1)[0].trim().replace(/\.$/, "");

    if (cargo === "") {
        return original;
    }
    return cargo.charAt(0).toUpperCase() + cargo.slice(1);
}
