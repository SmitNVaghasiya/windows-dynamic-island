import { AlertButton, AlertText } from "../../../../components/island/alert";
import { useT } from "../../../../core/i18n";
import { useIsland } from "../../../../core/island";
import { formatElapsed } from "../format";
import type { AgentSessionRef } from "../types";
import { useDecide } from "./PermissionPrompt";
import { StatusGlyph } from "./StatusGlyph";

/**
 * A permission request as a one-line alert: the command and Deny / Allow.
 * "Always allow", the full command and the other requests are in the panel
 * (a click on the alert's background opens it).
 * Fork: a question or a plan is answered in the panel, where it can be read.
 */
export function PermissionAlert({ item, more }: { item: AgentSessionRef; more: number }) {
	const t = useT();
	const { agent, session } = item;
	// biome-ignore lint/style/noNonNullAssertion: only rendered for sessions with a pending permission
	const request = session.permission!;
	const { busy, error, decide } = useDecide(item);
	const island = useIsland();
	const project = session.title || agent.name;
	const where = [project, request.tool].join(" · ");

	if (request.questions || request.plan)
		return (
			<>
				<StatusGlyph agent={agent} status="waiting" size={22} />
				<AlertText
					title={t(request.questions ? "agents.permission.asks" : "agents.permission.plan", { project })}
					subtitle={more > 0 ? t("agents.permission.more", { n: more }) : undefined}
				/>
				<AlertButton color={agent.color} onClick={() => island.expand("ai-agents")}>
					{t("agents.permission.open")}
				</AlertButton>
			</>
		);

	return (
		<>
			<StatusGlyph agent={agent} status="waiting" size={22} />
			<AlertText
				title={request.detail ?? t("agents.permission.compact", { tool: request.tool })}
				titleClassName={request.detail ? "font-[Cascadia_Code,Consolas,monospace] text-[13px]" : undefined}
				subtitle={
					error ? (
						<span className="text-[#ff453a]">{error}</span>
					) : more > 0 ? (
						`${where} · ${t("agents.permission.more", { n: more })}`
					) : (
						where
					)
				}
			/>
			<AlertButton danger disabled={!!busy} onClick={() => decide("deny")}>
				{busy === "deny" ? "…" : t("agents.permission.deny")}
			</AlertButton>
			<AlertButton color={agent.color} disabled={!!busy} onClick={() => decide("allow")}>
				{busy === "allow" ? "…" : t("agents.permission.allow")}
			</AlertButton>
		</>
	);
}

/** An agent that finished, waits for an answer or got its limits back, as a one-line alert. */
export function AgentStatusAlert({ item }: { item: AgentSessionRef }) {
	const t = useT();
	const { agent, session } = item;
	const title =
		session.status === "done"
			? t("agents.alert.done", { agent: agent.name })
			: session.status === "waiting"
				? t("agents.alert.waiting", { agent: agent.name })
				: t("agents.status.limitsReset");
	const subtitle = (session.status === "done" && session.summary) || session.title;
	const took =
		session.status === "done" && session.turnStartedAt && session.finishedAt
			? formatElapsed(session.finishedAt - session.turnStartedAt)
			: null;

	return (
		<>
			<StatusGlyph agent={agent} status={session.status} size={22} />
			<AlertText title={title} subtitle={subtitle} />
			{took && <span className="flex-none pr-1 text-[12.5px] font-[650] text-text-dim tabular-nums">{took}</span>}
		</>
	);
}
