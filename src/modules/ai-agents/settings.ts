import type { SettingDef } from "../../core/settings";
import { soundVolume } from "../../settings/components/SoundVolume";

export const agentSettings = {
	/** Also read by the backend (`providers/claude/permissions.rs`). */
	approveInIsland: {
		key: "agents.approveInIsland",
		label: "agents.approveInIsland.label",
		description: "agents.approveInIsland.desc",
		default: true,
	},
	/** Fork: the top-right notification stack (`src/corner`). */
	corner: {
		key: "agents.corner",
		label: "agents.corner.label",
		description: "agents.corner.desc",
		default: true,
	},
	/** Fork: daily JSONL log of requests, answers and commands (`providers/claude/command_log.rs`). */
	commandLog: {
		key: "agents.commandLog",
		label: "agents.commandLog.label",
		description: "agents.commandLog.desc",
		default: true,
	},
	peekOnWaiting: {
		key: "agents.peekOnWaiting.label",
		label: "agents.peekOnWaiting.label",
		description: "agents.peekOnWaiting.desc",
		default: true,
	},
	peekOnDone: {
		key: "agents.peekOnDone.label",
		label: "agents.peekOnDone.label",
		default: false,
	},
	peekOnLimitsReset: {
		key: "agents.peekOnLimitsReset.label",
		label: "agents.peekOnLimitsReset.label",
		description: "agents.peekOnLimitsReset.desc",
		default: true,
	},
} satisfies Record<string, SettingDef>;

/**
 * Sounds for a session that finished or asks for permission, with the audio
 * file to play (`null`: the one shipped with the app) and its volume. Read by the backend
 * (`providers/claude/sounds.rs`); shown in `ClaudeSettings`.
 */
export const claudeSounds = {
	done: {
		enabled: { key: "agents.soundDone", label: "claude.sound.done", default: false } as SettingDef,
		file: { key: "agents.soundDoneFile", label: "claude.sound.done", default: null } as SettingDef<string | null>,
		volume: soundVolume("agents.soundDoneVolume", "claude.sound.done"),
	},
	permission: {
		// Fork: on by default (also in `sounds.rs`), so a waiting request is heard.
		enabled: { key: "agents.soundPermission", label: "claude.sound.permission", default: true } as SettingDef,
		file: { key: "agents.soundPermissionFile", label: "claude.sound.permission", default: null } as SettingDef<
			string | null
		>,
		volume: soundVolume("agents.soundPermissionVolume", "claude.sound.permission"),
	},
};
