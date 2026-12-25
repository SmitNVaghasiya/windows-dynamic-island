import { FolderOpenIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { IconButton } from "../../../components/ui/button";
import { Segmented } from "../../../components/ui/form";
import { Empty } from "../../../components/ui/text";
import { providerAction } from "../../../core/bridge";
import { useLocale, useT } from "../../../core/i18n";
import { hoursMinutes, SCREENTIME_INDIGO, SCREENTIME_PROVIDER, type ScreenTimeState } from "../types";

type Range = "today" | "week";

/** Time per app, today or in the last 7 days. */
export function ScreenTimePanel({ state }: { state: ScreenTimeState | undefined }) {
	const t = useT();
	const locale = useLocale();
	const [range, setRange] = useState<Range>("today");

	// The backend only works the lists out while they're on screen.
	useEffect(() => {
		providerAction(SCREENTIME_PROVIDER, "watch", true);
		return () => void providerAction(SCREENTIME_PROVIDER, "watch", false);
	}, []);

	const time = (ms: number) => {
		const { h, m } = hoursMinutes(ms);
		if (h) return t("screentime.hoursMinutes", { h, m });
		return m ? t("screentime.minutes", { m }) : t("screentime.underMinute");
	};

	const apps = state?.[range] ?? [];
	const longest = apps[0]?.ms ?? 1;
	const total = apps.reduce((sum, app) => sum + app.ms, 0);
	const busiest = Math.max(1, ...(state?.days.map((d) => d.ms) ?? []));

	return (
		<div className="flex h-full flex-col gap-2" onClick={(e) => e.stopPropagation()}>
			<div className="flex items-center gap-2.5">
				<span className="min-w-0 flex-1 truncate text-[20px] font-bold tabular-nums">{time(total)}</span>
				<Segmented
					value={range}
					onChange={setRange}
					options={[
						{ value: "today", label: t("screentime.today") },
						{ value: "week", label: t("screentime.week") },
					]}
				/>
				<IconButton
					title={t("screentime.openFolder")}
					onClick={() => providerAction(SCREENTIME_PROVIDER, "openFolder")}
				>
					<FolderOpenIcon size={13} />
				</IconButton>
			</div>
			{range === "week" && !!state && (
				<div className="flex h-14 flex-none items-end gap-1.5">
					{state.days.map((day) => (
						<div
							key={day.date}
							className="flex h-full flex-1 flex-col items-center justify-end gap-0.5"
							title={time(day.ms)}
						>
							<div
								className="min-h-0.5 w-full rounded-[4px]"
								style={{ height: `${(day.ms / busiest) * 100}%`, background: SCREENTIME_INDIGO }}
							/>
							<span className="flex-none text-[10px] text-text-faint">
								{new Date(`${day.date}T12:00`).toLocaleDateString(locale, { weekday: "short" })}
							</span>
						</div>
					))}
				</div>
			)}
			{apps.length ? (
				<ul className="flex min-h-0 flex-1 list-none flex-col gap-1 overflow-y-auto [scrollbar-width:none]" data-scroll>
					{apps.map((app) => (
						<li
							key={`${app.exe} ${app.name}`}
							className="flex h-8 flex-none items-center gap-2.5 rounded-[9px] bg-card px-2.5"
						>
							{app.icon ? (
								<img src={app.icon} alt="" className="size-4.5 flex-none" />
							) : (
								<span className="size-4.5 flex-none rounded-[5px] bg-white/10" />
							)}
							<span className="w-44 flex-none truncate text-[12.5px]">{app.name}</span>
							<span className="h-1.5 min-w-0 flex-1 rounded-full bg-white/8">
								<span
									className="block h-full min-w-1 rounded-full"
									style={{ width: `${(app.ms / longest) * 100}%`, background: SCREENTIME_INDIGO }}
								/>
							</span>
							<span className="w-20 flex-none text-right text-[12px] text-text-dim tabular-nums">{time(app.ms)}</span>
						</li>
					))}
				</ul>
			) : (
				<Empty>{t("screentime.empty")}</Empty>
			)}
		</div>
	);
}
