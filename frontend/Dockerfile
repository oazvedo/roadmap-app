# Servidor de desenvolvimento do Vite. O docker-compose.yml monta src/ e public/ por cima,
# então mudanças no código aparecem sem recriar a imagem.
FROM node:24-alpine
WORKDIR /app
RUN chown node:node /app
USER node
COPY --chown=node:node package.json package-lock.json ./
RUN npm ci
COPY --chown=node:node . .
EXPOSE 5173
CMD ["npm", "run", "dev", "--", "--host"]
