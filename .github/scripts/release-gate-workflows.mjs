import { readFileSync, readdirSync } from "node:fs";

const folder = new URL("../workflows/", import.meta.url);
export const workflows = readdirSync(folder)
  .filter((name) => /release\.ya?ml$/.test(name))
  .map((name) => {
    const text = readFileSync(new URL(name, folder), "utf8");
    const publish = text.split(/^ {2}publish:\s*$/m)[1]?.split(/^ {2}[\w-]+:/m)[0] ?? "";
    const bodies = [...publish.matchAll(/^ {8}run: \|\n((?: {10}.*\n|\n)+)/gm)].map((match) =>
      match[1].replace(/^ {10}/gm, ""),
    );
    return { name, text, publish, bodies };
  });

export function writeGuards(bodies) {
  return [
    ...new Set(
      bodies
        .map(
          (body) => body.match(/^publication_started=.*\nrelease_write\(\) \{\n[\s\S]*?^\}/m)?.[0],
        )
        .filter(Boolean),
    ),
  ];
}
