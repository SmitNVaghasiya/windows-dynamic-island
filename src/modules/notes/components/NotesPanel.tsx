import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { command, providerAction } from "../../../core/bridge";
import { useT } from "../../../core/i18n";
import { useIsland } from "../../../core/island";

/** Numbers the changes, so that the backend keeps the newest one. */
let lastSeq = 0;

export function NotesPanel() {
	const t = useT();
	const island = useIsland();
	/** `undefined` until read: nothing can be typed over a note not shown yet. */
	const [text, setText] = useState<string>();
	const [failed, setFailed] = useState(false);
	const field = useRef<HTMLTextAreaElement>(null);

	// biome-ignore lint/correctness/useExhaustiveDependencies: mount only
	useEffect(() => {
		providerAction<string>("notes", "load").then(
			(saved) => setText(saved ?? ""),
			() => setFailed(true),
		);
		return () => {
			providerAction("notes", "flush");
			island.keepOpen(false, "notes");
		};
	}, []);

	function change(value: string) {
		setText(value);
		lastSeq = Math.max(lastSeq + 1, Date.now());
		providerAction("notes", "set", { text: value, seq: lastSeq });
	}

	function takeKeyboard() {
		island.keepOpen(true, "notes");
		command("focus_island");
		window.setTimeout(() => field.current?.focus(), 30);
	}

	function onKeyDown(e: KeyboardEvent<HTMLTextAreaElement>) {
		if (e.key !== "Escape") return;
		e.preventDefault();
		field.current?.blur();
		command("restore_focus");
		island.collapse();
	}

	return (
		<div className="flex h-full flex-col pt-1" onClick={(e) => e.stopPropagation()}>
			<textarea
				ref={field}
				className="min-h-0 w-full flex-1 resize-none rounded-[14px] bg-white/7 px-3.5 py-2.5 text-[13px] text-text outline-none select-text [scrollbar-width:none] placeholder:text-text-faint"
				aria-label={t("notes.title")}
				placeholder={failed ? t("notes.failed") : t("notes.placeholder")}
				value={text ?? ""}
				readOnly={text === undefined}
				data-scroll
				data-no-drag
				onChange={(e) => change(e.target.value)}
				onKeyDown={onKeyDown}
				onMouseDown={takeKeyboard}
				onFocus={() => island.keepOpen(true, "notes")}
				onBlur={() => island.keepOpen(false, "notes")}
			/>
		</div>
	);
}
