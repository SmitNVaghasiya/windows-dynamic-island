import { defineMock, provider } from "./kit";

const MIN = 60_000;
const app = (name: string, minutes: number) => ({ name, exe: name, icon: null, ms: minutes * MIN });

const state = provider("screentime", {
	today: [
		app("Visual Studio Code", 194),
		app("Google Chrome", 131),
		app("Windows Terminal Host", 48),
		app("Slack", 0.5),
	],
	week: [
		app("Visual Studio Code", 1210),
		app("Google Chrome", 905),
		app("Windows Terminal Host", 300),
		app("Slack", 95),
	],
	days: [310, 420, 0, 95, 505, 640, 373].map((minutes, i) => ({
		date: new Date(Date.now() - (6 - i) * 86_400_000).toLocaleDateString("sv"),
		ms: minutes * MIN,
	})),
});

export const screentime = defineMock({ label: "Screen time", start: state.publish });
