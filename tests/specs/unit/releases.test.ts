// @vitest-environment jsdom
import { expect, it, vi } from "vitest";
import { describe as describeChange } from "@lib/domain/releases";
import { apiClient } from "@lib/api/client";
import { pageSchema } from "@lib/validation/releases";
import { guestUnread, mergeReads, saveReads } from "@lib/storage/release-reads";

it("formats Classic fields and rejects unknown categories", () => {
  const event = {
    id: 1,
    runId: "run",
    modelId: "one",
    modelName: "One",
    changeType: "updated",
    fieldName: "contextWindowTokens",
    previousValue: 128000,
    nextValue: 256000,
    occurredAt: 0,
    categories: ["llm"],
    isRead: false,
  };
  const page = { events: [event], latestId: 1, unreadCount: 1, nextCursor: null };
  const row = pageSchema.parse(page).events[0];
  expect(describeChange(row)).toBe("Context window changed from 128,000 tokens to 256,000 tokens");
  expect(
    describeChange({ ...row, fieldName: "family", previousValue: ["A", "B"], nextValue: ["C"] }),
  ).toBe("Family changed from A B to C");
  expect(
    describeChange({
      ...row,
      fieldName: "categoryDetails",
      previousValue: null,
      nextValue: { hasBias: true },
    }),
  ).toContain("unspecified to has bias = yes");
  expect(describeChange({ ...row, fieldName: null, changeType: "retired" })).toBe(
    "Removed from play",
  );
  expect(
    describeChange({
      ...row,
      fieldName: "categoryDetails.language-model.toolUse",
      previousValue: false,
      nextValue: true,
    }),
  ).toBe("LLM · Tool use changed from no to yes");
  event.categories = ["hardcore"];
  expect(pageSchema.safeParse(page).success).toBe(false);
});
it("merges guest reads only after a successful sync", async () => {
  saveReads({ eventIds: [2, 2, 4] });
  expect(guestUnread(5)).toBe(3);
  saveReads({ throughId: 3 });
  expect(guestUnread(5)).toBe(1);
  const send = vi
    .spyOn(apiClient, "readReleases")
    .mockRejectedValueOnce(new Error("offline"))
    .mockResolvedValue(undefined);
  await expect(mergeReads()).rejects.toThrow("offline");
  expect(guestUnread(5)).toBe(1);
  await mergeReads();
  expect(send).toHaveBeenCalledWith({ throughId: 3 });
  expect(send).toHaveBeenCalledWith({ eventIds: [4] });
  expect(guestUnread(5)).toBe(5);
  send.mockRestore();
});
