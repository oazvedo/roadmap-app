import { StrictMode } from "react";
import "@fontsource-variable/red-hat-display";
import "@fontsource-variable/red-hat-mono";
import "@fontsource-variable/red-hat-text";
import { createRoot } from "react-dom/client";
import "@/styles/globals.css";
import { App } from "./App";

const elementoRaiz = document.getElementById("root");

if (!elementoRaiz) {
    throw new Error("Elemento #root não encontrado no index.html");
}

createRoot(elementoRaiz).render(
    <StrictMode>
        <App />
    </StrictMode>,
);
