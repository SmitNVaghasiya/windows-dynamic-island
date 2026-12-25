import {
	AppWindowIcon,
	CalculatorIcon,
	FileIcon,
	FolderIcon,
	SearchIcon,
	SettingsIcon,
	WrenchIcon,
} from "lucide-react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { command, providerAction } from "../../../core/bridge";
import { cn } from "../../../core/cn";
import { useT } from "../../../core/i18n";
import { useIsland } from "../../../core/island";
import { useShortcutKeys } from "../../../core/shortcuts";
import { LAUNCHER_BLUE, LAUNCHER_PROVIDER, type LaunchItem, launcherFocus } from "../store";

/** The index is asked once typing pauses this long (ms). */
const FILES_DELAY = 140;
/** Grows across openings, so the backend can tell old questions from new. */
let lastSeq = 0;

interface Files {
	names: LaunchItem[];
	contents: LaunchItem[];
}

const NO_FILES: Files = { names: [], contents: [] };

const ICONS = {
	app: AppWindowIcon,
	setting: SettingsIcon,
	tool: WrenchIcon,
	file: FileIcon,
	folder: FolderIcon,
	answer: CalculatorIcon,
};

/**
 * Everything found for what is typed. Apps, settings and sums come from memory
 * at once; files follow from the Windows Search index.
 */
function useResults(query: string, opened: number) {
	const [quick, setQuick] = useState<LaunchItem[]>([]);
	const [files, setFiles] = useState<Files>(NO_FILES);
	const [failed, setFailed] = useState(false);

	// biome-ignore lint/correctness/useExhaustiveDependencies: `opened` asks again once the apps are read
	useEffect(() => {
		let current = true;
		providerAction<LaunchItem[]>(LAUNCHER_PROVIDER, "search", { query }).then((found) => {
			if (current) setQuick(found ?? []);
		});
		return () => {
			current = false;
		};
	}, [query, opened]);

	useEffect(() => {
		let current = true;
		setFiles(NO_FILES);
		setFailed(false);
		if (!query.trim()) return;
		const timer = window.setTimeout(() => {
			lastSeq = Math.max(Date.now(), lastSeq + 1);
			providerAction<Files | null>(LAUNCHER_PROVIDER, "files", { query, seq: lastSeq }).then(
				(found) => current && setFiles(found ?? NO_FILES),
				() => current && setFailed(true),
			);
		}, FILES_DELAY);
		return () => {
			current = false;
			window.clearTimeout(timer);
		};
	}, [query]);

	return { quick, files, failed };
}

export function LauncherPanel() {
	const t = useT();
	const island = useIsland();
	const hotkey = useShortcutKeys("launcher");
	const focusPending = launcherFocus.use();
	const [query, setQuery] = useState("");
	const [selected, setSelected] = useState(0);
	const [opened, setOpened] = useState(0);
	const [error, setError] = useState("");
	const input = useRef<HTMLInputElement>(null);
	const list = useRef<HTMLDivElement>(null);
	const { quick, files, failed } = useResults(query, opened);

	const groups = [
		{ label: query.trim() ? null : t("search.recent"), items: quick },
		{ label: t("search.files"), items: files.names },
		{ label: t("search.contents"), items: files.contents },
	].filter((g) => g.items.length);
	const items = groups.flatMap((g) => g.items);
	const current = Math.min(selected, items.length - 1);

	// The app list is read (again, when old) only as the panel opens.
	// biome-ignore lint/correctness/useExhaustiveDependencies: mount and unmount only
	useEffect(() => {
		providerAction(LAUNCHER_PROVIDER, "refresh").then(() => setOpened((n) => n + 1));
		return () => island.keepOpen(false, "search");
	}, []);

	// Global shortcut: take the keyboard.
	// biome-ignore lint/correctness/useExhaustiveDependencies: runs only when a focus request arrives
	useEffect(() => {
		if (!focusPending) return;
		launcherFocus.set(false);
		takeKeyboard();
		input.current?.select();
	}, [focusPending]);

	// biome-ignore lint/correctness/useExhaustiveDependencies: follows the selection
	useEffect(() => {
		list.current?.querySelector("[data-selected=true]")?.scrollIntoView({ block: "nearest" });
	}, [current]);

	function takeKeyboard() {
		island.keepOpen(true, "search");
		command("focus_island");
		window.setTimeout(() => input.current?.focus(), 30);
	}

	function close() {
		input.current?.blur();
		island.collapse();
	}

	async function open(item: LaunchItem, reveal: boolean) {
		setError("");
		try {
			if (item.kind === "answer") {
				await navigator.clipboard.writeText(item.target);
				// Nothing opens, so the keyboard goes back to be able to paste it.
				command("restore_focus");
			} else await providerAction(LAUNCHER_PROVIDER, reveal ? "reveal" : "open", { item });
			close();
		} catch (e) {
			setError(String(e));
		}
	}

	function onKeyDown(e: KeyboardEvent<HTMLInputElement>) {
		if (e.key === "ArrowDown" || e.key === "ArrowUp") {
			e.preventDefault();
			const step = e.key === "ArrowDown" ? 1 : -1;
			if (items.length) setSelected((current + step + items.length) % items.length);
		} else if (e.key === "Enter") {
			e.preventDefault();
			const item = items[current];
			if (item) open(item, e.ctrlKey);
		} else if (e.key === "Escape") {
			e.preventDefault();
			command("restore_focus");
			close();
		}
	}

	let index = 0;
	return (
		<div className="flex h-full flex-col gap-1.5 pt-1" onClick={(e) => e.stopPropagation()}>
			<div className="flex h-9.5 flex-none items-center gap-1.5 rounded-[19px] bg-white/7 pr-3.5 pl-3.5" data-no-drag>
				<SearchIcon size={14} color={LAUNCHER_BLUE} />
				<input
					ref={input}
					className="h-full min-w-0 flex-1 bg-transparent px-1 text-[14px] text-text outline-none select-text placeholder:text-text-faint"
					value={query}
					placeholder={t("search.placeholder")}
					spellCheck={false}
					onChange={(e) => {
						setQuery(e.target.value);
						setSelected(0);
						setError("");
					}}
					onKeyDown={onKeyDown}
					onMouseDown={takeKeyboard}
					onFocus={() => island.keepOpen(true, "search")}
					onBlur={() => island.keepOpen(false, "search")}
				/>
				{hotkey && <span className="flex-none text-[11.5px] text-text-faint">{hotkey}</span>}
			</div>
			<div ref={list} className="min-h-0 flex-1 overflow-y-auto [scrollbar-width:none]" data-scroll>
				{groups.map((group) => (
					<div key={group.label ?? "best"}>
						{group.label && <div className="px-2.5 pt-1.5 pb-0.5 text-[11px] text-text-faint">{group.label}</div>}
						{group.items.map((item) => {
							const i = index++;
							const Icon = ICONS[item.kind];
							return (
								<button
									type="button"
									key={`${item.kind}:${item.target}`}
									data-selected={i === current}
									className={cn(
										"flex h-9 w-full items-center gap-2.5 rounded-xl px-2.5 text-left",
										i === current && "bg-white/10",
									)}
									// The keyboard stays in the field.
									onMouseDown={(e) => e.preventDefault()}
									onMouseMove={() => setSelected(i)}
									onClick={(e) => open(item, e.ctrlKey)}
								>
									<Icon size={15} className="flex-none text-text-dim" />
									<span className="max-w-[60%] flex-none truncate text-[13px] font-medium">{item.name}</span>
									<span className="min-w-0 flex-1 truncate text-right text-[11.5px] text-text-faint">
										{item.detail || t(`search.kind.${item.kind}`)}
									</span>
								</button>
							);
						})}
					</div>
				))}
				{!items.length && query.trim() && (
					<div className="px-2.5 py-3 text-[12px] text-text-faint">{t("search.none")}</div>
				)}
			</div>
			<div className="flex flex-none items-center justify-between gap-3 px-2.5 text-[11px] text-text-faint">
				<span className={cn("truncate", (error || failed) && "text-danger")}>
					{error || t(failed ? "search.indexFailed" : "search.indexedOnly")}
				</span>
				<button
					type="button"
					className="flex-none underline hover:text-text"
					onMouseDown={(e) => e.preventDefault()}
					onClick={() => providerAction(LAUNCHER_PROVIDER, "indexing")}
				>
					{t("search.indexing")}
				</button>
			</div>
		</div>
	);
}
