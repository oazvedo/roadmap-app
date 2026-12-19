export function MarcaCareerRoadmap() {
    return (
        <span className="inline-flex items-center gap-2.5 font-display text-lg font-semibold text-primary">
            <span aria-hidden="true" className="flex size-8 items-center justify-center rounded-lg bg-brand-solid">
                <svg viewBox="0 0 16 16" className="size-4 fill-none stroke-[#111111] stroke-2">
                    <path d="M3 8h9M8.5 4l4 4-4 4" strokeLinecap="round" strokeLinejoin="round" />
                </svg>
            </span>
            <span>
                career<span className="text-brand-700">/</span>roadmap
            </span>
        </span>
    );
}
