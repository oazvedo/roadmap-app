#!/usr/bin/env bash
# Uso: bash evals/rodar.sh [modelo] [esforco]
set -euo pipefail
cd "$(dirname "$0")/../backend"

read -rsp "Cole a chave da xAI (ela não aparece) e aperte Enter: " EVAL_CHAVE < /dev/tty
echo
EVAL_CHAVE="${EVAL_CHAVE//[[:space:]]/}"
if [[ "$EVAL_CHAVE" != xai-* ]]; then
    echo "Isso não parece uma chave da xAI: ela começa com xai-. Nada foi enviado."
    exit 1
fi

export EVAL_CHAVE EVAL_PROVEDOR=xai EVAL_MODELO="${1:-grok-4.7}" EVAL_ESFORCO="${2:-low}"
echo "Rodando $EVAL_MODELO em $EVAL_ESFORCO. Leva alguns minutos."
cargo test -q -p infra --test eval_roadmap -- --ignored --nocapture
