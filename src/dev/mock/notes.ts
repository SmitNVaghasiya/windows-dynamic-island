import { defineMock } from "./kit";

let text = "Call the bank on Monday.\nIdeas for the island:";

export const notes = defineMock({
	label: "Notes",
	actions: {
		notes: {
			load: () => text,
			set: (change) => {
				text = (change as { text: string }).text;
			},
			flush: () => {},
		},
	},
});
