#!/usr/bin/env bash
# Uso: bash evals/rodar.sh [modelo] [esforco] [roadmap|fase]
set -euo pipefail
cd "$(dirname "$0")/../backend"

CONJUNTO="${3:-roadmap}"
if [[ "$CONJUNTO" != roadmap && "$CONJUNTO" != fase ]]; then
    echo "O terceiro argumento é roadmap ou fase. Nada foi enviado."
    exit 1
fi

read -rsp "Cole a chave da xAI (ela não aparece) e aperte Enter: " EVAL_CHAVE < /dev/tty
echo
EVAL_CHAVE="${EVAL_CHAVE//[[:space:]]/}"
if [[ "$EVAL_CHAVE" != xai-* ]]; then
    echo "Isso não parece uma chave da xAI: ela começa com xai-. Nada foi enviado."
    exit 1
fi

export EVAL_CHAVE EVAL_PROVEDOR=xai EVAL_MODELO="${1:-grok-4.7}" EVAL_ESFORCO="${2:-low}"
echo "Rodando os casos de $CONJUNTO com $EVAL_MODELO em $EVAL_ESFORCO. Leva alguns minutos."
cargo test -q -p infra --test eval_roadmap "eval_01_$CONJUNTO" -- --ignored --nocapture
