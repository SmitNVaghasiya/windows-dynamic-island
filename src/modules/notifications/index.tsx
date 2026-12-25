import { BellIcon } from "lucide-react";
/**
 * Windows notifications — WhatsApp, Teams, Outlook… mirrored into the
 * island. New ones arrive as alerts (through the activities module); this
 * module keeps the recent history. Backend: `src-tauri/src/providers/notifications/`.
 */
import { Badge } from "../../components/Glyph";
import { Marquee } from "../../components/Marquee";
import { useProvider } from "../../core/bridge";
import type { IslandModule, ModuleView } from "../../core/types";
import { useNow } from "../ai-agents/common/format";
import { NotificationsPanel } from "./components/NotificationsPanel";
import { NotificationsSettings } from "./components/NotificationsSettings";
import { NOTIFICATION_BLUE, NOTIFICATIONS_PROVIDER, type NotificationsState } from "./types";

/** An unread notification this recent keeps a spot in the compact island; the count stays. */
const UNREAD_WINDOW_MS = 5 * 60_000;
const ROW = 52;

export const notificationsModule: IslandModule = {
	id: "notifications",
	title: "notifications.title",
	settingsIcon: <BellIcon size={14} />,
	SettingsSection: NotificationsSettings,
	useView(): ModuleView {
		const state = useProvider<NotificationsState>(NOTIFICATIONS_PROVIDER);
		const items = state?.items ?? [];
		const now = useNow(30_000, items.length > 0);
		const unread = items.filter((i) => !i.read);
		const latest = items[0];
		const recent = !!latest && !latest.read && now - latest.receivedAt < UNREAD_WINDOW_MS;

		return {
			active: recent,
			priority: 30,
			hidden: items.length === 0,
			accent: NOTIFICATION_BLUE,
			icon: <BellIcon size={14} color={NOTIFICATION_BLUE} />,
			compact: latest && {
				left: (
					<>
						<Badge icon="bell" image={latest.logo} color={NOTIFICATION_BLUE} size={24} radius={7} glyphSize={12} />
						<Marquee text={latest.title} className="max-w-55 text-[13px] font-semibold" />
					</>
				),
				right: null,
				width: 340,
			},
			// Stays on the closed island until they're opened or cleared.
			ambient: unread.length ? (
				<span className="flex size-8.5 flex-col items-center justify-center gap-px">
					<BellIcon size={15} color={NOTIFICATION_BLUE} />
					<span className="text-[10.5px]/none font-bold tabular-nums">{unread.length}</span>
				</span>
			) : undefined,
			expanded: <NotificationsPanel state={state} />,
			expandedSize: { width: 560, height: 66 + Math.min(Math.max(items.length, 1), 4) * ROW },
		};
	},
};
