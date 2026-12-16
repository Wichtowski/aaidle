import { z } from "zod";
import { focusedClassicCategories } from "../domain/models/model-types";
const id = z.int().positive();
export const summarySchema = z.object({
  latestId: z.int().nonnegative(),
  unreadCount: z.int().nonnegative(),
});
export const pageSchema = summarySchema.extend({
  nextCursor: id.nullable(),
  events: z.array(
    z.object({
      id,
      runId: z.string().min(1),
      modelId: z.string().min(1),
      modelName: z.string().min(1),
      changeType: z.enum(["added", "updated", "restored", "retired"]),
      fieldName: z.string().nullable(),
      previousValue: z.json(),
      nextValue: z.json(),
      occurredAt: z.int().nonnegative(),
      categories: z.array(z.enum(focusedClassicCategories)),
      isRead: z.boolean(),
    }),
  ),
});
export type ReleaseEvent = z.infer<typeof pageSchema>["events"][number];
