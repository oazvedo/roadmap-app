type PropsMarcaCareerRoadmap = {
    sobreNoite?: boolean;
};

export function MarcaCareerRoadmap({ sobreNoite = false }: PropsMarcaCareerRoadmap) {
    return (
        <span className={`inline-flex items-center gap-2.5 ${sobreNoite ? "text-white" : "text-brand-600"}`}>
            <svg aria-hidden="true" viewBox="0 0 32 26" className="h-6.5 w-8 fill-none" strokeWidth="6" strokeLinecap="round">
                <path d="M4 22h4.5a4.5 4.5 0 0 0 4.5-4.5v-1A4.5 4.5 0 0 1 17.5 12H19" className="stroke-current" />
                <path d="M28 4h.01" className={sobreNoite ? "stroke-ceu" : "stroke-brand-400"} strokeWidth="8" />
            </svg>
            <strong className="font-display text-xl font-extrabold tracking-[-0.01em] whitespace-nowrap">Career Roadmap</strong>
        </span>
    );
}
