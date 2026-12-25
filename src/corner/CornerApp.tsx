import { XIcon } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { command, providerAction, useProvider, useTauriEvent } from "../core/bridge";
import { useSyncLocale, useT } from "../core/i18n";
import { quietSettings, useQuietHours } from "../core/quietHours";
import { readSetting, useSettings } from "../core/settings";
import { claudeAgent } from "../modules/ai-agents/claude";
import { PermissionPrompt, replyRequest } from "../modules/ai-agents/common/components/PermissionPrompt";
import { useNow } from "../modules/ai-agents/common/format";
import { agentSettings } from "../modules/ai-agents/settings";
import { NOTIFICATIONS_PROVIDER, type NotificationsState } from "../modules/notifications/types";

/** Shown at most; older info cards drop off the bottom. */
const MAX_INFO = 6;

interface InfoCard {
	key: string;
	title: string;
	text: string | null;
	/** Click: open what it's about. */
	open?: () => void;
	/** Its Windows notification: closing the card dismisses it there too. */
	notification?: number;
}

/**
 * Fork: the top-right notification stack. Permission requests (and questions,
 * plans) stay until answered; "finished" alerts and app notifications stay
 * until closed with x. Reports its height so the window fits the cards.
 * Quiet hours hold cards back until they end; permission requests get through
 * unless that's turned off (Settings, Behavior).
 */
export function CornerApp() {
	useSyncLocale();
	const t = useT();
	const settings = useSettings();
	const enabled = readSetting(settings, agentSettings.corner);
	const quiet = useQuietHours(settings);
	const showAsking = enabled && (!quiet || readSetting(settings, quietSettings.allowBlocking));
	const snapshot = claudeAgent.useAgent();
	const notifications = useProvider<NotificationsState>(NOTIFICATIONS_PROVIDER)?.items;
	const now = useNow(1000);
	const [info, setInfo] = useState<InfoCard[]>([]);
	const add = (card: InfoCard) =>
		setInfo((list) => [card, ...list.filter((c) => c.key !== card.key)].slice(0, MAX_INFO));

	useTauriEvent("island://permission-reply", () => showAsking && replyRequest.set(true));

	// A session that just finished.
	const statuses = useRef(new Map<string, string>());
	// biome-ignore lint/correctness/useExhaustiveDependencies: reacts to new snapshots only
	useEffect(() => {
		for (const s of snapshot.sessions) {
			const before = statuses.current.get(s.id);
			statuses.current.set(s.id, s.status);
			if (s.status === "done" && before && before !== "done")
				add({
					key: `done:${s.id}:${s.finishedAt}`,
					title: `${s.title} · ${t("agents.corner.done")}`,
					text: s.summary ?? null,
					open: s.cwd ? () => claudeAgent.openSession?.(s) : undefined,
				});
		}
	}, [snapshot.sessions]);

	// App notifications that arrived after the corner started.
	const seen = useRef<Set<number> | null>(null);
	// biome-ignore lint/correctness/useExhaustiveDependencies: reacts to new notifications only
	useEffect(() => {
		if (!notifications) return;
		if (!seen.current) {
			seen.current = new Set(notifications.map((n) => n.id));
			return;
		}
		for (const n of notifications) {
			if (seen.current.has(n.id)) continue;
			seen.current.add(n.id);
			add({
				key: `n:${n.id}`,
				notification: n.id,
				title: n.app ? `${n.app} · ${n.title}` : n.title,
				text: n.body,
				open: () => providerAction(NOTIFICATIONS_PROVIDER, "open", n.id),
			});
		}
	}, [notifications]);

	// Dismissed in Windows (or by its app): its card goes too.
	useTauriEvent<number[]>("island://notifications-gone", (ids) =>
		setInfo((list) => list.filter((c) => c.notification === undefined || !ids.includes(c.notification))),
	);

	const dismiss = (closed: InfoCard[]) => {
		for (const c of closed)
			if (c.notification !== undefined) providerAction(NOTIFICATIONS_PROVIDER, "dismiss", c.notification);
		setInfo((list) => list.filter((c) => !closed.includes(c)));
	};

	// Oldest first, like the backend: the shortcuts answer the top card.
	const asking = showAsking
		? snapshot.sessions
				.filter((s) => s.permission)
				.sort((a, b) => (a.permission?.since ?? 0) - (b.permission?.since ?? 0))
		: [];
	const cards = enabled && !quiet ? info : [];

	// Keep the window exactly as tall as the stack (0 hides it).
	const stack = useRef<HTMLDivElement>(null);
	useLayoutEffect(() => {
		const el = stack.current;
		if (!el) return;
		const report = () => command("corner_resize", { height: el.offsetHeight });
		const observer = new ResizeObserver(report);
		observer.observe(el);
		report();
		return () => observer.disconnect();
	}, []);

	// A hidden window may get no ResizeObserver calls, so report when a card comes or goes too.
	// biome-ignore lint/correctness/useExhaustiveDependencies: runs when the number of cards changes
	useLayoutEffect(() => {
		command("corner_resize", { height: stack.current?.offsetHeight ?? 0 });
	}, [asking.length, cards.length]);

	return (
		// Taller than the screen: it scrolls. The stack inside still reports its full height.
		<div className="max-h-screen overflow-y-auto [scrollbar-width:none]">
			<div ref={stack} className="flex w-full flex-col gap-2">
				{asking.map((session, i) => (
					<div key={session.permission?.id} className="rounded-[20px] bg-black/92">
						<PermissionPrompt item={{ agent: claudeAgent, session }} now={now} more={0} primary={i === 0} />
					</div>
				))}
				{cards.map((card) => (
					<div
						key={card.key}
						className="flex items-start gap-2 rounded-[18px] bg-black/92 px-4 py-3 text-text shadow-[inset_0_0_0_1px_var(--hairline)]"
					>
						<button
							type="button"
							className="min-w-0 flex-1 text-left"
							onClick={() => {
								card.open?.();
								setInfo((list) => list.filter((c) => c.key !== card.key));
							}}
						>
							<div className="truncate text-[13px] font-[650]">{card.title}</div>
							{card.text && <div className="line-clamp-2 text-[12px] text-text-dim">{card.text}</div>}
						</button>
						<button
							type="button"
							title={t("agents.corner.close")}
							className="-my-1 -mr-2 grid size-9 flex-none place-items-center rounded-full bg-white/12 text-text hover:bg-white/25"
							onClick={() => dismiss([card])}
						>
							<XIcon size={18} />
						</button>
					</div>
				))}
				{cards.length > 1 && (
					<button
						type="button"
						className="self-end rounded-full bg-black/80 px-3 py-1 text-[11px] text-text-dim hover:text-text"
						onClick={() => dismiss(cards)}
					>
						{t("agents.corner.clear")}
					</button>
				)}
			</div>
		</div>
	);
}
