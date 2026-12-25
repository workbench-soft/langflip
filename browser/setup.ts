import { browserMatchers } from "@workbench-soft/accessibility-checks";
import { expect } from "vitest";
import { auditWithEvidence } from "./evidence.ts";

declare module "vitest" {
  interface Matchers<R, T> {
    toBeAccessible(): Promise<void>;
  }
  interface ProvidedContext {
    view: { theme: "light" | "dark"; width: number };
  }
}

expect.extend(browserMatchers(auditWithEvidence));
