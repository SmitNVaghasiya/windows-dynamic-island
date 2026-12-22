import type { AgentSession, AgentStatus } from "./types";

const RANK: Record<AgentStatus, number> = { waiting: 0, limitsReset: 1, working: 2, done: 3, idle: 4 };

/**
 * Order of the sessions in the island. Permission requests come first, whatever
 * the session's status, and oldest first: the one on screen must be the one the
 * allow / deny shortcuts answer (`permissions.rs`, `decide_oldest`). The rest go
 * by status, then the last active one first.
 */
export function compareSessions(a: AgentSession, b: AgentSession): number {
	if (a.permission && b.permission) return a.permission.since - b.permission.since;
	return (
		Number(!!b.permission) - Number(!!a.permission) || RANK[a.status] - RANK[b.status] || b.lastEventAt - a.lastEventAt
	);
}
