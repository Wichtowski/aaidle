import type { ReleaseEvent } from "../validation/releases";
import {
  focusedClassicCategories,
  classicCategoryDetails,
  type ClassicCategory,
} from "./models/model-types";
export const categoryLabel = (id: ClassicCategory) =>
  id === "object-detection" ? "Object Detection" : classicCategoryDetails[id].label;
const labels: Record<string, string> = {
  contextWindowTokens: "Context window",
  minPool: "Difficulty tier",
  categoryDetails: "Category details",
  useCases: "Use cases",
  weightAvailability: "Weight availability",
  inputModalities: "Input modalities",
  outputModalities: "Output modalities",
  reasoningSupport: "Reasoning support",
  releaseDate: "Release date",
};
function format(value: unknown, field: string): string {
  if (value == null) return "unspecified";
  if (Array.isArray(value)) {
    return value.map((v) => format(v, field)).join(field === "family" ? " " : " · ") || "none";
  }
  if (typeof value === "object") {
    return (
      Object.entries(value)
        .map(([k, v]) => k.replace(/([A-Z])/g, " $1").toLowerCase() + " = " + format(v, k))
        .join(", ") || "none"
    );
  }
  if (typeof value === "number") {
    return value.toLocaleString("en-US") + (field === "contextWindowTokens" ? " tokens" : "");
  }
  if (typeof value === "boolean") return value ? "yes" : "no";
  if (field === "categories") {
    const match = focusedClassicCategories.find(
      (c) => classicCategoryDetails[c].catalogCategory === value,
    );
    if (match) return categoryLabel(match);
  }
  return String(value);
}
export function describe(event: ReleaseEvent) {
  const field = event.fieldName;
  if (!field) {
    return {
      added: "Added to the Classic catalog",
      retired: "Removed from play",
      restored: "Available to play again",
      updated: "Catalog updated",
    }[event.changeType];
  }
  const key = field.split(".").at(-1) || field;
  const category = focusedClassicCategories.find(
    (c) => classicCategoryDetails[c].catalogCategory === field.split(".")[1],
  );
  const label = key.replace(/([A-Z])/g, " $1").toLowerCase();
  return (
    (category ? categoryLabel(category) + " · " : "") +
    (labels[key] ?? label.charAt(0).toUpperCase() + label.slice(1)) +
    " changed from " +
    format(event.previousValue, field) +
    " to " +
    format(event.nextValue, field)
  );
}
