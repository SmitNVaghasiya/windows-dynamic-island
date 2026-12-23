import { expect, test } from "bun:test";
import { compareSessions } from "./order";
import type { AgentSession } from "./types";

const session = (id: string, lastEventAt: number, since?: number) =>
	({ id, status: "waiting", lastEventAt, permission: since ? { since } : null }) as AgentSession;

test("permission requests come oldest first, like the shortcuts answer them", () => {
	// "new" was active last, but Ctrl+Alt+Y answers "old".
	const list = [session("new", 200, 200), session("quiet", 300), session("old", 100, 100)];
	expect(list.sort(compareSessions).map((s) => s.id)).toEqual(["old", "new", "quiet"]);
});

test("a request still counts while its session works on something else", () => {
	// Another tool of the session ran meanwhile, so its status went back to "working".
	const old = { ...session("old", 100, 100), status: "working" } as AgentSession;
	expect([session("new", 200, 200), old].sort(compareSessions).map((s) => s.id)).toEqual(["old", "new"]);
});

test("sessions with nothing to answer go by status, then the last active one first", () => {
	const list = [
		{ ...session("idle", 900), status: "idle" },
		{ ...session("before", 100), status: "working" },
		{ ...session("latest", 200), status: "working" },
	] as AgentSession[];
	expect(list.sort(compareSessions).map((s) => s.id)).toEqual(["latest", "before", "idle"]);
});
