import type { RouteObject } from "react-router";
import { PaginaInicial } from "@/features/saude";
import { PaginaNaoEncontrada } from "./PaginaNaoEncontrada";
import { LayoutApp } from "./layouts/LayoutApp";

export const rotas: RouteObject[] = [
    {
        element: <LayoutApp />,
        children: [
            { path: "/", element: <PaginaInicial /> },
            { path: "*", element: <PaginaNaoEncontrada /> },
        ],
    },
];
