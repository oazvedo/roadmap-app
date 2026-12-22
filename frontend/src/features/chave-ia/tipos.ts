export type Provedor = "anthropic" | "openai" | "xai" | "openai_compatible";

export type ConfigIa = {
    provider: Provedor;
    model: string | null;
    baseUrl: string | null;
    maskedKey: string;
    status: "valid" | "invalid" | "unverified";
    lastTestedAt: string | null;
};
