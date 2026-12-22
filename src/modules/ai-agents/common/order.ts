import type { AgentSession, AgentStatus } from "./types";

const RANK: Record<AgentStatus, number> = { waiting: 0, limitsReset: 1, working: 2, done: 3, idle: 4 };

/**
 * Order of the sessions in the island: by status, then the last active one
 * first. Permission requests go oldest first instead, so the one on screen is
 * the one the allow / deny shortcuts answer (`permissions.rs`, `decide_oldest`).
 */
export function compareSessions(a: AgentSession, b: AgentSession): number {
	const byStatus = RANK[a.status] - RANK[b.status];
	if (byStatus) return byStatus;
	if (a.permission && b.permission) return a.permission.since - b.permission.since;
	return Number(!!b.permission) - Number(!!a.permission) || b.lastEventAt - a.lastEventAt;
}
