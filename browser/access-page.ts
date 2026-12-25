import { test as base } from "./page.ts";

/** The macOS permissions the page reads. A state turns them on one by one. */
export type Access = { accessibility: boolean; monitoring: boolean; ready: boolean };

export const test = base.extend<{ access: Access }>({
  access: async ({ page, settings }, provide) => {
    const access = { accessibility: false, monitoring: false, ready: false };
    await page.route(`${settings.url}api`, async (route) => {
      const response = await route.fetch();
      const data: Record<string, unknown> = await response.json();
      await route.fulfill({ response, json: { ...data, permissions: access } });
    });
    await provide(access);
    await page.unroute(`${settings.url}api`);
  },
});
