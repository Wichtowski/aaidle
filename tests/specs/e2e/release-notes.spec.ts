import { test, expect } from "@playwright/test";
test("release bell tracks only visible changes across category views", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    const url = new URL(route.request().url());
    if (!url.pathname.includes("release-notes")) return route.fulfill({ json: { user: null } });
    const category = url.searchParams.get("category");
    const events = ["llm", "cv"]
      .map((id, i) => ({
        id: i + 1,
        runId: "run",
        modelId: id,
        modelName: i ? "Vision Example" : "Language Example",
        changeType: "added",
        fieldName: null,
        previousValue: null,
        nextValue: null,
        occurredAt: 100,
        categories: [id],
        isRead: false,
      }))
      .filter((e) => !category || e.categories.includes(category));
    return route.fulfill({ json: { latestId: 2, unreadCount: 2, nextCursor: null, events } });
  });
  await page.goto("/credits");
  await expect(page.getByRole("link", { name: "Release notes, 2 unread" })).toBeVisible();
  await page.goto("/release-notes?category=cv");
  await expect(page.getByText("Vision Example")).toBeVisible();
  await expect(page.getByText("Language Example")).toHaveCount(0);
  await expect(page.getByRole("link", { name: "Release notes, 1 unread" })).toBeVisible();
  await page.reload();
  await expect(page.getByRole("link", { name: "Release notes, 1 unread" })).toBeVisible();
  await page.getByRole("link", { name: "All", exact: true }).click();
  await expect(page.getByText("Language Example")).toBeVisible();
  await expect(page.getByRole("link", { name: "Release notes", exact: true })).toBeVisible();
});
