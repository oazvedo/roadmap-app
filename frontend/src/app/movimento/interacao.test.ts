import { expect, it } from "vitest";
import { ultimaInteracao } from "./interacao";

it("marca no documento se a última interação foi pelo teclado", () => {
    document.body.dispatchEvent(new Event("keydown", { bubbles: true }));
    expect(document.documentElement.dataset.interacao).toBe("teclado");

    document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(document.documentElement.dataset.interacao).toBe("ponteiro");
    expect(ultimaInteracao()?.teclado).toBe(false);
});
