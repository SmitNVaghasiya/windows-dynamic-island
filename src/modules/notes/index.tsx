import { NotebookPenIcon } from "lucide-react";
/**
 * Fork: notes. One plain-text scratchpad, saved as you type.
 * Backend: `src-tauri/src/providers/notes/`.
 */
import type { IslandModule, ModuleView } from "../../core/types";
import { NotesPanel } from "./components/NotesPanel";

const NOTES_YELLOW = "#FFD60A";

export const notesModule: IslandModule = {
	id: "notes",
	title: "notes.title",
	settingsIcon: <NotebookPenIcon size={14} />,
	useView(): ModuleView {
		return {
			active: false,
			priority: 0,
			accent: NOTES_YELLOW,
			icon: <NotebookPenIcon size={14} color={NOTES_YELLOW} />,
			expanded: <NotesPanel />,
			expandedSize: { width: 540, height: 220 },
		};
	},
};
