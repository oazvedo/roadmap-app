/** Resposta do GET /health. */
export type Saude = {
    status: "ok" | "degraded";
    database: "ok" | "unavailable";
};
