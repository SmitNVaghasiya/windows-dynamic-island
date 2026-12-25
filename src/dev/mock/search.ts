import { defineMock } from "./kit";

const item = (kind: string, name: string, target: string, detail = "") => ({ kind, name, target, detail });
const all = [
	item("app", "Notepad", "notepad"),
	item("setting", "Display", "ms-settings:display"),
	item("tool", "Device Manager", "devmgmt.msc"),
];
const matching = (payload: unknown) => {
	const q = ((payload as { query?: string }).query ?? "").toLowerCase();
	return all.filter((i) => i.name.toLowerCase().includes(q));
};

export const search = defineMock({
	label: "Launcher",
	actions: {
		launcher: {
			search: matching,
			files: () => ({
				names: [item("file", "notes.txt", "C:\\demo\\notes.txt", "C:\\demo")],
				contents: [item("file", "plan.docx", "C:\\demo\\plan.docx", "C:\\demo")],
			}),
			open: () => null,
		},
	},
});
