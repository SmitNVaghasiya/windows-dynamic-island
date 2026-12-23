import { getCurrentWindow } from "@tauri-apps/api/window";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { command, isTauri } from "../../../../core/bridge";
import { useT } from "../../../../core/i18n";
import { createStore, useIsland } from "../../../../core/island";
import { formatAgo } from "../format";
import type { AgentSessionRef, PermissionDecision, QuestionAnswers } from "../types";
import { allAnswered, joinAnswers, type Picked, QuestionPicker } from "./QuestionPicker";
import { StatusGlyph } from "./StatusGlyph";

/** Fork: shown in the top-right corner window, which takes the keyboard itself. */
const inCorner = isTauri && getCurrentWindow().label === "corner";

/** Fork: the reply shortcut was pressed; the prompt (once shown) opens its reply box. */
export const replyRequest = createStore(false);

/** Answers a session's permission request; `busy` is the decision on its way. Resolves to whether it went through. */
export function useDecide({ agent, session }: AgentSessionRef) {
	const [busy, setBusy] = useState<PermissionDecision | null>(null);
	const [error, setError] = useState<string | null>(null);
	const decide = async (decision: PermissionDecision, message?: string, answers?: QuestionAnswers) => {
		if (!agent.decide) return false;
		setBusy(decision);
		setError(null);
		try {
			await agent.decide(session, decision, message, answers);
			return true;
		} catch (e) {
			setError(String(e));
			setBusy(null);
			return false;
		}
	};
	return { busy, error, decide };
}

/**
 * A permission request answered from the island: what the agent wants to do
 * and Allow / Always / Deny. Answering in the terminal or the editor still
 * works; the request then just goes away.
 */
export function PermissionPrompt({
	item,
	now,
	more,
	primary = true,
}: {
	item: AgentSessionRef;
	now: number;
	more: number;
	/** Fork: the card the reply shortcut opens (the oldest request). */
	primary?: boolean;
}) {
	const t = useT();
	const { agent, session } = item;
	// biome-ignore lint/style/noNonNullAssertion: only rendered for sessions with a pending permission
	const request = session.permission!;
	const { busy, error, decide } = useDecide(item);
	// Fork: typed reply, sent as a Deny with the text as Claude's instructions.
	const island = useIsland();
	const input = useRef<HTMLTextAreaElement>(null);
	const [replying, setReplying] = useState(false);
	const [reply, setReply] = useState("");
	/** Keeps the backend's copy: the deny shortcut sends it too, and it never reaches this window. */
	const draft = (text: string) => agent.draftReply?.(session, text);
	const denyMessage = (replying && reply.trim()) || undefined;
	// Fork: questions to answer / a plan to approve instead of a yes/no.
	const [answers, setAnswers] = useState<Picked>({});
	const questions = request.questions ?? null;
	const canAllow = !questions || allAnswered(questions, answers);
	const picked = questions ? joinAnswers(answers) : undefined;

	function openReply() {
		setReplying(true);
		draft(reply);
		island.keepOpen(true);
		command(inCorner ? "corner_keyboard" : "focus_island", inCorner ? { take: true } : undefined);
		window.setTimeout(() => input.current?.focus(), 30);
	}
	const replyPending = replyRequest.use();
	// biome-ignore lint/correctness/useExhaustiveDependencies: runs only when a reply request arrives
	useEffect(() => {
		if (!replyPending || !primary) return;
		replyRequest.set(false);
		openReply();
	}, [replyPending]);

	// Answered elsewhere while typing: give the keyboard back.
	const replyingRef = useRef(false);
	replyingRef.current = replying;
	// biome-ignore lint/correctness/useExhaustiveDependencies: unmount only
	useEffect(
		() => () => {
			if (replyingRef.current) closeReply();
		},
		[],
	);

	function closeReply() {
		setReplying(false);
		draft("");
		island.keepOpen(false);
		if (inCorner) command("corner_keyboard", { take: false });
		command("restore_focus");
	}

	function onReplyKey(e: KeyboardEvent<HTMLTextAreaElement>) {
		if (e.key === "Enter" && !e.shiftKey) {
			e.preventDefault();
			if (denyMessage)
				decide("deny", denyMessage).then((ok) => {
					if (ok) closeReply();
				});
		} else if (e.key === "Escape") {
			e.preventDefault();
			closeReply();
		}
	}

	return (
		<div
			className="flex flex-col gap-2.5 rounded-[20px] bg-card px-4 py-3.5 shadow-[inset_0_0_0_1px_rgba(255,189,46,0.35)]"
			style={{ "--agent": agent.color } as React.CSSProperties}
		>
			<div className="flex min-w-0 items-center gap-2">
				<StatusGlyph agent={agent} status="waiting" size={16} />
				<span className="min-w-0 flex-1 truncate text-[14px] font-[650]">
					{t(
						questions ? "agents.permission.asks" : request.plan ? "agents.permission.plan" : "agents.permission.title",
						{ project: session.title || agent.name, tool: request.tool },
					)}
				</span>
				{more > 0 && (
					<span className="flex-none rounded-full bg-[rgba(255,189,46,0.16)] px-2 py-px text-[11px] font-bold text-warn">
						{t("agents.permission.more", { n: more })}
					</span>
				)}
				<span className="flex-none text-[11px] text-text-faint">{formatAgo(t, request.since, now)}</span>
			</div>
			{request.detail && (
				<pre
					className="max-h-13 overflow-y-auto rounded-[10px] bg-black/35 px-2.5 py-2 font-[Cascadia_Code,Consolas,monospace] text-[11.5px]/[1.45] break-all whitespace-pre-wrap text-text [scrollbar-width:none]"
					data-scroll
				>
					{request.detail}
				</pre>
			)}
			{questions && <QuestionPicker questions={questions} answers={answers} onChange={setAnswers} />}
			{request.plan && (
				<pre
					className="max-h-48 overflow-y-auto rounded-[10px] bg-black/35 px-2.5 py-2 text-[12px]/[1.45] whitespace-pre-wrap text-text [scrollbar-width:none]"
					data-scroll
				>
					{request.plan}
				</pre>
			)}
			{replying && (
				<div className="flex flex-col gap-1">
					<textarea
						ref={input}
						rows={2}
						value={reply}
						disabled={!!busy}
						placeholder={t("agents.permission.replyPlaceholder")}
						className="w-full resize-none rounded-[10px] bg-black/35 px-2.5 py-2 text-[12.5px] text-text outline-none placeholder:text-text-faint"
						onChange={(e) => {
							setReply(e.target.value);
							draft(e.target.value);
						}}
						onKeyDown={onReplyKey}
					/>
					<span className="text-[11px] text-text-faint">{t("agents.permission.replyHint")}</span>
				</div>
			)}
			<div className="flex items-center gap-2">
				<button
					type="button"
					className="h-7 rounded-[14px] px-3.5 whitespace-nowrap text-[12px] font-bold transition-[filter,background] duration-150 disabled:opacity-55 bg-(--agent) text-white enabled:hover:brightness-112"
					disabled={!!busy || !canAllow}
					onClick={() => decide("allow", undefined, picked)}
				>
					{busy === "allow"
						? "…"
						: t(
								questions
									? "agents.permission.sendAnswers"
									: request.plan
										? "agents.permission.approvePlan"
										: "agents.permission.allow",
							)}
				</button>
				{request.always && !questions && !request.plan && (
					<button
						type="button"
						className="h-7 rounded-[14px] px-3.5 whitespace-nowrap text-[12px] font-bold transition-[filter,background] duration-150 disabled:opacity-55 bg-white/10 text-text enabled:hover:bg-white/18"
						disabled={!!busy}
						title={t("agents.permission.alwaysTitle", { rule: request.always })}
						onClick={() => decide("always")}
					>
						{busy === "always" ? "…" : t("agents.permission.always")}
					</button>
				)}
				<button
					type="button"
					className="h-7 rounded-[14px] px-3.5 whitespace-nowrap text-[12px] font-bold transition-[filter,background] duration-150 disabled:opacity-55 text-[#ff453a] enabled:hover:bg-[rgba(255,69,58,0.14)]"
					disabled={!!busy}
					onClick={() => decide("deny", denyMessage)}
				>
					{busy === "deny" ? "…" : t("agents.permission.deny")}
				</button>
				{!replying && (
					<button
						type="button"
						className="h-7 rounded-[14px] px-3.5 whitespace-nowrap text-[12px] font-bold transition-[filter,background] duration-150 disabled:opacity-55 bg-white/10 text-text enabled:hover:bg-white/18"
						disabled={!!busy}
						onClick={openReply}
					>
						{t("agents.permission.reply")}
					</button>
				)}
				{error ? (
					<span className="ml-auto truncate text-[11px] text-[#ff453a]">{error}</span>
				) : (
					!inCorner && (
						<span className="ml-auto truncate text-[11px] text-text-faint">{t("agents.permission.hint")}</span>
					)
				)}
			</div>
		</div>
	);
}
