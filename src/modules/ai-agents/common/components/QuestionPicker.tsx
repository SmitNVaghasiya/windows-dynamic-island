import { cn } from "../../../../core/cn";
import type { AgentQuestion, QuestionAnswers } from "../types";

/** Question text → picked labels (kept as a list: a label may contain ", "). */
export type Picked = Record<string, string[]>;

/** Fork: Claude Code's multiple-choice questions (`AskUserQuestion`), answered in the island. */
export function QuestionPicker({
	questions,
	answers,
	onChange,
}: {
	questions: AgentQuestion[];
	answers: Picked;
	onChange: (answers: Picked) => void;
}) {
	const toggle = (q: AgentQuestion, label: string) => {
		const picked = answers[q.question] ?? [];
		const next = q.multiSelect
			? picked.includes(label)
				? picked.filter((l) => l !== label)
				: [...picked, label]
			: [label];
		onChange({ ...answers, [q.question]: next });
	};

	return (
		<div className="flex max-h-48 flex-col gap-2.5 overflow-y-auto [scrollbar-width:none]" data-scroll>
			{questions.map((q) => {
				const picked = answers[q.question] ?? [];
				return (
					<div key={q.question} className="flex flex-col gap-1.5">
						<span className="text-[12.5px] font-[650] text-text">{q.question}</span>
						<div className="flex flex-wrap gap-1.5">
							{q.options.map((o) => (
								<button
									type="button"
									key={o.label}
									title={o.description}
									className={cn(
										"rounded-[12px] bg-white/8 px-2.5 py-1 text-[12px] text-text-dim hover:bg-white/14",
										picked.includes(o.label) && "bg-(--agent) text-white hover:bg-(--agent)",
									)}
									onClick={() => toggle(q, o.label)}
								>
									{o.label}
								</button>
							))}
						</div>
					</div>
				);
			})}
		</div>
	);
}

/** Every question has an answer. */
export const allAnswered = (questions: AgentQuestion[], answers: Picked) =>
	questions.every((q) => !!answers[q.question]?.length);

/** What Claude Code expects: multi-select labels joined with commas. */
export const joinAnswers = (answers: Picked): QuestionAnswers =>
	Object.fromEntries(
		Object.entries(answers)
			.filter(([, labels]) => labels.length)
			.map(([q, labels]) => [q, labels.join(", ")]),
	);
