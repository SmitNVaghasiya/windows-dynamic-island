import type { ControlsState, Volume } from "../../modules/controls/types";
import { defineMock, provider } from "./kit";

const state = provider<ControlsState>("controls", {
	volume: { level: 0.6, muted: false },
	micMuted: false,
	outputs: [
		{ id: "speakers", name: "Speakers", default: true },
		{ id: "headset", name: "Headset", default: false },
	],
	canSwitch: true,
	apps: [
		{ key: "browser", name: "Browser", icon: null, level: 0.8, muted: false, active: true },
		{ key: "player", name: "Music player", icon: null, level: 0.4, muted: true, active: false },
	],
	screens: [{ id: "internal", builtIn: true, level: 0.7 }],
});

export const controls = defineMock({
	label: "Quick Controls",
	start: state.publish,
	actions: {
		controls: {
			volume: (p) => state.set((s) => ({ ...s, volume: s.volume && { ...s.volume, ...(p as Partial<Volume>) } })),
			app: (p) => {
				const { key, ...change } = p as Partial<Volume> & { key: string };
				state.set((s) => ({ ...s, apps: s.apps.map((a) => (a.key === key ? { ...a, ...change } : a)) }));
			},
			mic: (p) => state.set((s) => ({ ...s, micMuted: (p as Volume).muted })),
			output: (p) => {
				const { id } = p as { id: string };
				state.set((s) => ({ ...s, outputs: s.outputs.map((o) => ({ ...o, default: o.id === id })) }));
			},
			brightness: (p) => {
				const { id, level } = p as { id: string; level: number };
				state.set((s) => ({ ...s, screens: s.screens.map((x) => (x.id === id ? { ...x, level } : x)) }));
			},
		},
	},
});
