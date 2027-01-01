import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { desfazerStatusSkill, mudarStatusSkill } from "../api/skills-api";
import type { Skill, StatusSkill } from "../tipos";
import { CHAVE_SKILLS } from "./use-skills";

export function useMudarStatusSkill({ id, name }: Skill) {
    const queryClient = useQueryClient();

    function atualizarSkills() {
        return queryClient.invalidateQueries({ queryKey: CHAVE_SKILLS });
    }

    // Fora da mutação: o "Desfazer" do toast continua valendo depois que o cartão sai da tela.
    async function desfazer() {
        try {
            await desfazerStatusSkill(id);
        } catch (erro) {
            mostrarToast({ tipo: "erro", titulo: "Não foi possível desfazer", detalhe: (erro as ErroApi).message });
        }
        await atualizarSkills();
    }

    function aoMudar() {
        mostrarToast({ tipo: "sucesso", titulo: `Status de ${name} salvo`, acao: { texto: "Desfazer", aoAcionar: desfazer } });
        return atualizarSkills();
    }

    function aoFalhar(erro: ErroApi) {
        mostrarToast({ tipo: "erro", titulo: "O status não foi salvo", detalhe: erro.message });
        return atualizarSkills();
    }

    const mutacao = useMutation<Skill, ErroApi, StatusSkill>({
        mutationFn: (status) => mudarStatusSkill(id, status),
        onSuccess: aoMudar,
        onError: aoFalhar,
    });

    return { mudar: mutacao.mutate, estaMudando: mutacao.isPending };
}
