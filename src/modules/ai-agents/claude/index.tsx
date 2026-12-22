/**
 * Claude Code agent. Backend: `src-tauri/src/providers/claude/`.
 */
import { providerAction } from "../../../core/bridge";
import type { AgentDefinition } from "../common/types";
import { ClaudeIcon } from "./ClaudeIcon";
import { ClaudeSettings } from "./ClaudeSettings";
import { useClaude } from "./useClaude";

export const claudeAgent: AgentDefinition = {
	id: "claude",
	name: "Claude",
	color: "#D97757",
	Icon: ClaudeIcon,
	useAgent: useClaude,
	usageUrl: "https://claude.ai/settings/usage",
	// Fork: jumps to the session's terminal tab when it was started with `cc`.
	openSession: (session) => providerAction("claude", "openSession", { id: session.id, cwd: session.cwd }),
	decide: (session, decision, message, answers) =>
		providerAction("claude", "permission", { id: session.permission?.id, decision, message, answers }),
	draftReply: (session, text) => providerAction("claude", "draftReply", { id: session.permission?.id, text }),
	SettingsSection: ClaudeSettings,
};
