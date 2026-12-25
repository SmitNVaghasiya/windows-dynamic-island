import { defineMock, provider } from "./kit";

const KEYS = ["cpu", "memory", "gpu", "down", "up"] as const;
const history = Object.fromEntries(KEYS.map((k) => [k, [] as number[]])) as Record<(typeof KEYS)[number], number[]>;

const state = provider("monitor", {
	cpu: 0,
	gpu: 0,
	memoryUsed: 10.4 * 1024 ** 3,
	memoryTotal: 16 * 1024 ** 3,
	down: 0,
	up: 0,
	history: { ...history },
	cores: 16,
});

/** One second of wobbling numbers; `load` pushes CPU/GPU up. */
let load = 0;
function tick() {
	const t = Date.now() / 1000;
	const sample = {
		cpu: Math.min(100, 22 + 14 * Math.sin(t / 5) + Math.random() * 8 + load),
		memory: 61 + Math.sin(t / 20) * 2,
		gpu: Math.min(100, 35 + 30 * Math.sin(t / 9) + load),
		down: 400_000 + Math.random() * 2_600_000,
		up: 20_000 + Math.random() * 90_000,
	};
	for (const k of KEYS) {
		history[k].push(sample[k]);
		if (history[k].length > 60) history[k].shift();
	}
	const { memory: _, ...now } = sample;
	state.set((s) => ({ ...s, ...now, history: { ...history } }));
}

let apps = [
	["Google Chrome", 12.4, 2.1, 6.2, 340_000, true, true],
	["Visual Studio Code", 6.1, 1.3, 0.4, 25_000, true, true],
	["Node.js", 3.2, 0.3, 0, 900_000, true, false],
	["Windows Explorer", 0.8, 0.2, 0.1, 2000, false, true],
	["Island for Windows", 0.5, 0.15, 0.3, 500, false, true],
	["Spotify", 0.4, 0.45, 0, 1000, true, true],
].map(([name, cpu, gb, gpu, io, canEnd, window]) => ({
	id: name as string,
	name,
	cpu,
	memory: (gb as number) * 1024 ** 3,
	gpu,
	io,
	canEnd,
	window,
}));

/** Spotify ignores being asked to close, to show "Force end". */
const end = (id: unknown) => (apps = apps.filter((a) => a.id !== id));

export const monitor = defineMock({
	label: "System monitor",
	start() {
		tick();
		setInterval(tick, 1000);
	},
	actions: {
		monitor: {
			apps: () => apps,
			close: (id) => {
				if (id !== "Spotify") end(id);
				return 1;
			},
			running: (id) => apps.some((a) => a.id === id),
			force: (id) => void end(id),
		},
	},
	controls: [{ kind: "toggle", label: "Heavy load", value: () => load > 0, set: (on) => (load = on ? 50 : 0) }],
});
