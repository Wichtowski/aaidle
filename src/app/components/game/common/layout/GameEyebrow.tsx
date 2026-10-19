import type { ReactNode } from "react";
import { FadeSwap } from "../../../ui/FadeSwap";
import { PageEyebrow } from "../../../ui/PageEyebrow";
import type { GameFamily } from "@lib/validation/streaks";
import { GameDateNavigation } from "./GameDateNavigation";
import { DailySummaryButton } from "../completion/DailySummaryButton";

export function GameEyebrow({
  game,
  family,
  date,
  variant,
  historyPath,
}: {
  game: ReactNode;
  family: GameFamily;
  date: ReactNode;
  variant: ReactNode;
  historyPath?: string;
}) {
  return (
    <PageEyebrow>
      <FadeSwap identity={`${String(game)}:${String(date)}:${String(variant)}`}>
        <span className="game-eyebrow">
          <span>{game}</span>
          <span aria-hidden="true">·</span>
          {typeof date === "string" ? (
            <GameDateNavigation date={date} basePath={historyPath ?? `/${family}`} />
          ) : (
            <span>{date}</span>
          )}
          <span aria-hidden="true">·</span>
          <span>{variant}</span>
        </span>
      </FadeSwap>
      <DailySummaryButton date={typeof date === "string" ? date : undefined} />
    </PageEyebrow>
  );
}
