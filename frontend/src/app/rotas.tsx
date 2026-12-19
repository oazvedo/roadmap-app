import type { RouteObject } from "react-router";
import { PaginaInicial } from "@/features/saude";
import { PaginaNaoEncontrada } from "./PaginaNaoEncontrada";
import { RotaProtegida } from "./RotaProtegida";
import { LayoutApp } from "./layouts/LayoutApp";

export const rotas: RouteObject[] = [
    {
        element: <RotaProtegida />,
        children: [
            {
                element: <LayoutApp />,
                children: [{ path: "/", element: <PaginaInicial /> }],
            },
        ],
    },
    {
        element: <LayoutApp />,
        children: [{ path: "*", element: <PaginaNaoEncontrada /> }],
    },
];
