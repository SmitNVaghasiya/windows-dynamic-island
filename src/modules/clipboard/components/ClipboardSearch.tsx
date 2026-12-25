import { SearchIcon } from "lucide-react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { command, providerAction } from "../../../core/bridge";
import { useT } from "../../../core/i18n";
import { useIsland } from "../../../core/island";
import { CLIPBOARD_PROVIDER, CLIPBOARD_YELLOW, type ClipItem, clipAction } from "../types";

const HOLD = "clipboard-search";

/** The backend searches the whole entries: the UI only has their start. */
export function useClipboardSearch(items: ClipItem[]) {
	const [query, setQuery] = useState("");
	const [ids, setIds] = useState<number[]>();
	const wanted = query.trim();

	// Again when the list changes, so new copies show up.
	useEffect(() => {
		if (!wanted || !items.length) return setIds(undefined);
		let stale = false;
		providerAction<number[]>(CLIPBOARD_PROVIDER, "search", { query: wanted }).then((found) => {
			if (!stale) setIds(found ?? []);
		});
		return () => {
			stale = true;
		};
	}, [wanted, items]);

	return { query, setQuery, matches: wanted && ids ? items.filter((i) => ids.includes(i.id)) : undefined };
}

/** Enter pastes the first entry, Ctrl+Enter only copies it, Esc goes back. */
export function ClipboardSearch({
	search,
	first,
	onPick,
}: {
	search: ReturnType<typeof useClipboardSearch>;
	first: ClipItem | undefined;
	onPick: (item: ClipItem) => void;
}) {
	const t = useT();
	const island = useIsland();
	const input = useRef<HTMLInputElement>(null);

	// biome-ignore lint/correctness/useExhaustiveDependencies: unmount only
	useEffect(() => () => island.keepOpen(false, HOLD), []);

	function takeKeyboard() {
		island.keepOpen(true, HOLD);
		command("focus_island");
		window.setTimeout(() => input.current?.focus(), 30);
	}

	function onKeyDown(e: KeyboardEvent<HTMLInputElement>) {
		if (e.key === "Enter" && first) {
			e.preventDefault();
			if (e.ctrlKey) clipAction("copy", first.id);
			else onPick(first);
		} else if (e.key === "Escape") {
			e.preventDefault();
			search.setQuery("");
			input.current?.blur();
			command("restore_focus");
			island.collapse();
		}
	}

	return (
		<div className="flex h-8 flex-none items-center gap-1.5 rounded-full bg-white/7 px-3" data-no-drag>
			<SearchIcon size={13} color={CLIPBOARD_YELLOW} />
			<input
				ref={input}
				className="h-full min-w-0 flex-1 bg-transparent px-1 text-[13px] text-text outline-none select-text placeholder:text-text-faint"
				value={search.query}
				placeholder={t("clipboard.search")}
				aria-label={t("clipboard.search")}
				spellCheck={false}
				onChange={(e) => search.setQuery(e.target.value)}
				onKeyDown={onKeyDown}
				onMouseDown={takeKeyboard}
				onFocus={() => island.keepOpen(true, HOLD)}
				onBlur={() => island.keepOpen(false, HOLD)}
			/>
		</div>
	);
}
