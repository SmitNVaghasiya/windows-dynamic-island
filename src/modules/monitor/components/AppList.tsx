import { XIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { iconButton, TextButton } from "../../../components/ui/button";
import { providerAction } from "../../../core/bridge";
import { cn } from "../../../core/cn";
import { useLocale, useT } from "../../../core/i18n";
import { type AppRow, MONITOR_PROVIDER } from "../types";
import { formatGb, formatRate } from "./MonitorPanel";

const EVERY_MS = 2000;
/** How long an app gets to close before "Force end" is offered. */
const CLOSE_MS = 3000;
const GRID = "grid grid-cols-[1fr_52px_64px_46px_72px_24px] items-center gap-2 px-2";
const COLUMNS = [
	{ key: "cpu", label: "monitor.cpu" },
	{ key: "memory", label: "monitor.memory" },
	{ key: "gpu", label: "monitor.gpu" },
	{ key: "io", label: "monitor.apps.disk" },
] as const;

type Column = (typeof COLUMNS)[number]["key"];
/** The app being closed: asked about, waiting for it, offered force, or why it failed. */
type Ending = { app: AppRow; step: "ask" | "closing" | "force" } | { app: AppRow; step: "failed"; error: string };

const action = <T,>(name: string, id?: string) => providerAction<T>(MONITOR_PROVIDER, name, id);

/** What each app uses, read while it's on screen; the X closes one. */
export function AppList() {
	const t = useT();
	const locale = useLocale();
	const [apps, setApps] = useState<AppRow[]>([]);
	const [sort, setSort] = useState<Column>("cpu");
	const [ending, setEnding] = useState<Ending | null>(null);

	useEffect(() => {
		let timer: ReturnType<typeof setTimeout>;
		let gone = false;
		const read = async () => {
			const list = await action<AppRow[]>("apps").catch(() => []);
			if (gone) return;
			setApps(list ?? []);
			timer = setTimeout(read, EVERY_MS);
		};
		read();
		return () => {
			gone = true;
			clearTimeout(timer);
		};
	}, []);

	useEffect(() => {
		if (ending?.step !== "closing") return;
		const { app } = ending;
		const timer = setTimeout(async () => {
			setEnding((await action<boolean>("running", app.id)) ? { app, step: "force" } : null);
		}, CLOSE_MS);
		return () => clearTimeout(timer);
	}, [ending]);

	const failed = (app: AppRow) => (error: unknown) => setEnding({ app, step: "failed", error: String(error) });
	const close = (app: AppRow) => {
		setEnding({ app, step: "closing" });
		action<number>("close", app.id)
			.then((windows) => windows === 0 && setEnding({ app, step: "force" }))
			.catch(failed(app));
	};
	const force = (app: AppRow) =>
		action("force", app.id)
			.then(() => setEnding(null))
			.catch(failed(app));

	const sorted = [...apps].sort((a, b) => b[sort] - a[sort] || a.name.localeCompare(b.name));
	const percent = (v: number) =>
		`${new Intl.NumberFormat(locale, { maximumFractionDigits: v < 10 ? 1 : 0 }).format(v)}%`;
	const memory = (bytes: number) =>
		bytes < 1024 ** 3 ? `${Math.round(bytes / 1024 ** 2)} MB` : formatGb(bytes, locale);

	return (
		<div className="flex min-h-0 flex-1 flex-col rounded-[14px] bg-card py-1.5 text-[12px]">
			{ending ? (
				<div className="flex min-h-6 items-center gap-1 px-2">
					<span className="line-clamp-2 min-w-0 flex-1" role="status">
						{ending.step === "ask" &&
							t(ending.app.window ? "monitor.apps.ask" : "monitor.apps.askForce", { app: ending.app.name })}
						{ending.step === "closing" && t("monitor.apps.closing", { app: ending.app.name })}
						{ending.step === "force" && t("monitor.apps.stillRunning", { app: ending.app.name })}
						{ending.step === "failed" &&
							t(
								ending.error === "needsAdmin"
									? "monitor.apps.needsAdmin"
									: ending.error === "stillRunning"
										? "monitor.apps.stillRunning"
										: "monitor.apps.notAllowed",
								{ app: ending.app.name },
							)}
					</span>
					{ending.step === "ask" && ending.app.window && (
						<TextButton onClick={() => close(ending.app)}>{t("monitor.apps.close")}</TextButton>
					)}
					{(ending.step === "force" || (ending.step === "ask" && !ending.app.window)) && (
						<TextButton className="text-danger" onClick={() => force(ending.app)}>
							{t("monitor.apps.force")}
						</TextButton>
					)}
					<TextButton onClick={() => setEnding(null)}>
						{t(ending.step === "failed" ? "monitor.apps.ok" : "monitor.apps.cancel")}
					</TextButton>
				</div>
			) : (
				<div className={cn(GRID, "min-h-6 text-text-faint")}>
					<span>{t("monitor.apps.name")}</span>
					{COLUMNS.map((c) => (
						<button
							type="button"
							key={c.key}
							aria-pressed={sort === c.key}
							className={cn("text-right hover:text-text", sort === c.key && "font-semibold text-text")}
							onClick={() => setSort(c.key)}
						>
							{t(c.label)}
						</button>
					))}
				</div>
			)}
			<ul className="min-h-0 flex-1 list-none overflow-y-auto [scrollbar-width:none]" data-scroll>
				{sorted.map((app) => (
					<li key={app.id} className={cn(GRID, "h-6.5 tabular-nums hover:bg-white/6")}>
						<span className="truncate">{app.name}</span>
						<span className="text-right">{percent(app.cpu)}</span>
						<span className="text-right">{memory(app.memory)}</span>
						<span className="text-right">{percent(app.gpu)}</span>
						<span className="text-right text-text-dim">{formatRate(app.io, locale)}</span>
						{app.canEnd && (
							<button
								type="button"
								className={iconButton({ size: "sm", tone: "danger" })}
								aria-label={t("monitor.apps.end", { app: app.name })}
								title={t("monitor.apps.end", { app: app.name })}
								onClick={() => setEnding({ app, step: "ask" })}
							>
								<XIcon size={13} />
							</button>
						)}
					</li>
				))}
			</ul>
		</div>
	);
}
