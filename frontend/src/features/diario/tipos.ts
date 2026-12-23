export type Nota = {
    id: string;
    content: string;
    /** AAAA-MM-DD, sem fuso. */
    noteDate: string;
    tasks: { id: string; title: string }[];
    createdAt: string;
    updatedAt: string;
};

export type EntradaNota = Pick<Nota, "content" | "noteDate"> & { taskIds: string[] };
