import { Link, Outlet } from "react-router";
import { RouteProvider } from "@/providers/router-provider";

export function LayoutApp() {
    return (
        <RouteProvider>
            <div className="min-h-dvh bg-secondary">
                <header className="border-b border-secondary bg-primary px-4 py-4">
                    <Link to="/" className="font-display text-lg font-semibold text-primary">
                        Career Roadmap AI
                    </Link>
                </header>
                <main className="mx-auto max-w-3xl px-4 py-8">
                    <Outlet />
                </main>
            </div>
        </RouteProvider>
    );
}
