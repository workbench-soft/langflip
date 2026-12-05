import { spawn } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

export async function settingsFixture(initial = "enabled = true\n") {
  const directory = await mkdtemp(join(tmpdir(), "langflip-settings-browser-"));
  const file = join(directory, "settings.toml");
  await writeFile(file, initial);
  const executable = resolve(
    "target/debug",
    process.platform === "win32" ? "langflip.exe" : "langflip",
  );
  const child = spawn(executable, ["--settings-preview", file], {
    stdio: ["ignore", "pipe", "pipe"],
  });
  let diagnostics = "";
  child.stderr.on("data", (chunk) => {
    diagnostics += String(chunk);
  });
  const ready = Promise.withResolvers<string>();
  let output = "";
  child.stdout.on("data", (chunk) => {
    output += String(chunk);
    const match = output.match(/http:\/\/127\.0\.0\.1:\d+\/[a-f0-9]+\//);
    if (match) ready.resolve(match[0]);
  });
  child.once("error", ready.reject);
  child.once("exit", (code) =>
    ready.reject(new Error(`Settings preview exited ${code}: ${diagnostics}`)),
  );
  const timer = setTimeout(
    () => ready.reject(new Error(`Settings preview did not start: ${diagnostics}`)),
    15000,
  );
  try {
    const url = await ready.promise;
    return {
      url,
      file,
      close: async () => {
        child.kill();
        await new Promise<void>((resolve) =>
          child.exitCode !== null ? resolve() : child.once("exit", () => resolve()),
        );
        await rm(directory, { recursive: true, force: true });
      },
    };
  } catch (error) {
    child.kill();
    await rm(directory, { recursive: true, force: true });
    throw error;
  } finally {
    clearTimeout(timer);
  }
}
