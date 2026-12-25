import { defineConfig } from "vitest/config";

/** Each suite runs in both themes at a desktop and a phone width. */
const views = (["light", "dark"] as const).flatMap((theme) =>
  [1280, 390].map((width) => ({ theme, width })),
);

export default defineConfig({
  test: {
    maxWorkers: 2,
    projects: views.map((view) => ({
      test: {
        name: `${view.theme}-${view.width}`,
        environment: "node",
        include: ["browser/**/*.test.ts"],
        setupFiles: ["./browser/setup.ts"],
        provide: { view },
        retry: 0,
        testTimeout: 60_000,
        hookTimeout: 60_000,
      },
    })),
  },
});
