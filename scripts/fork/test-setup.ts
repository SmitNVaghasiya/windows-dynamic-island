/** Fork: `bun test` has no `import.meta.glob` (Vite's), so the tests load `i18n.ts` with no languages. */
import { plugin } from "bun";

plugin({
	name: "no-vite-glob",
	setup(build) {
		build.onLoad({ filter: /[\\/]core[\\/]i18n\.ts$/ }, async ({ path }) => ({
			contents: (await Bun.file(path).text()).replace(/import\.meta\.glob<\w+>\([^)]*\)/, "{}"),
			loader: "ts",
		}));
	},
});
