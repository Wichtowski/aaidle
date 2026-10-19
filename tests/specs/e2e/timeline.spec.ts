import { expect, test } from "../../fixtures/e2e";

test("Timeline screen loads with difficulty navigation", async ({ timelinePage }) => {
  await timelinePage.goto();

  await expect(timelinePage.heading).toBeVisible();
  await expect(timelinePage.difficultyNavigation).toBeVisible();
});

test("Timeline keeps submission disabled until every slot is filled", async ({ timelinePage }) => {
  await timelinePage.goto();

  await expect(timelinePage.heading).toBeVisible();
  await expect(timelinePage.submitButton).toBeDisabled();
});

test("Timeline pointer drag keeps the card preview under the cursor", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path.endsWith("/timeline/normal"))
      await route.fulfill({
        json: {
          challenge: {
            id: "6f1d1f43-7f0e-4a3c-9a55-2f7b4c3d9e10",
            date: new Date().toISOString().slice(0, 10),
            difficulty: "normal",
            expiresAt: "2099-10-01T00:00:00Z",
          },
          slots: [
            {
              position: 0,
              anchor: {
                id: "old",
                name: "Old anchor",
                itemKind: "model",
                releaseDate: "2019-01-01",
              },
            },
            { position: 1, anchor: null },
            { position: 2, anchor: null },
            {
              position: 3,
              anchor: {
                id: "new",
                name: "New anchor",
                itemKind: "model",
                releaseDate: "2024-01-01",
              },
            },
          ],
          movableModels: [
            { id: "a", name: "Model A", itemKind: "model" },
            { id: "b", name: "Model B", itemKind: "model" },
          ],
          progress: {
            solved: false,
            attemptLimit: null,
            attemptsRemaining: null,
            latestAttempt: null,
          },
        },
      });
    else if (path.endsWith("/auto-place"))
      await route.fulfill({
        json: {
          autoPlacements: [],
          incorrectSubmissions: 0,
          unlockEvery: 3,
          remainingAutoPlacements: 0,
          availableCardIds: ["a", "b"],
        },
      });
    else await route.fulfill({ json: { user: null } });
  });
  await page.goto("/timeline");
  const consent = page.getByRole("button", { name: /reject|necessary only|essential only/i });
  if (await consent.count()) await consent.first().click();
  const rules = page.getByRole("button", { name: "Got it", exact: true });
  if (await rules.count()) await rules.click();

  const card = page.getByRole("button", { name: /Model A/ });
  // The tray sits below the fold on phones, and the mouse only reaches the viewport
  await card.scrollIntoViewIfNeeded();
  const box = (await card.boundingBox())!;
  const grab = { x: 20, y: 15 };
  await page.mouse.move(box.x + grab.x, box.y + grab.y);
  await page.mouse.down();
  const cursor = { x: box.x + grab.x + 40, y: box.y + grab.y - 60 };
  await page.mouse.move(cursor.x, cursor.y, { steps: 8 });

  const preview = page.locator(".timeline-card--pointer-dragging");
  await expect(preview).toHaveCSS("position", "fixed");
  await expect
    .poll(async () => {
      const previewBox = (await preview.boundingBox())!;
      return Math.hypot(previewBox.x + grab.x - cursor.x, previewBox.y + grab.y - cursor.y);
    })
    .toBeLessThan(8);
  await page.mouse.up();
});
