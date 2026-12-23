/** AAAA-MM-DD no fuso da pessoa: `toISOString` daria o dia em UTC. */
export function dataLocal(momento: Date): string {
    const mes = String(momento.getMonth() + 1).padStart(2, "0");
    const dia = String(momento.getDate()).padStart(2, "0");
    return `${momento.getFullYear()}-${mes}-${dia}`;
}

export function formatarData(data: string): string {
    const [ano, mes, dia] = data.split("-").map(Number);
    return new Date(ano, mes - 1, dia).toLocaleDateString("pt-BR", { day: "numeric", month: "long", year: "numeric" });
}
