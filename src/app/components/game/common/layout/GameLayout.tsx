import type { ReactNode } from "react";
import type { GameFamily } from "@lib/validation/streaks";
import { DailyCountdown } from "./DailyCountdown";
import { GameStreak } from "./GameStreak";

export function GameIntro({
  eyebrow,
  family,
  title,
  titleId,
  description,
  expiresAt,
  onExpiry,
  completionCount,
  navigation,
  difficulty,
  input,
  reserveInputSlot = false,
  status,
}: {
  eyebrow: ReactNode;
  family: GameFamily;
  title: ReactNode;
  titleId?: string;
  description: ReactNode;
  expiresAt: string | null;
  onExpiry?: () => void;
  completionCount?: number | null;
  navigation?: ReactNode;
  difficulty?: ReactNode;
  input?: ReactNode;
  reserveInputSlot?: boolean;
  status?: ReactNode;
}) {
  return (
    <section className="game-intro" aria-labelledby={titleId}>
      <div className="game-intro__meta">
        {eyebrow}
        <div className="game-intro__timing">
          {expiresAt && <DailyCountdown expiresAt={expiresAt} onExpiry={onExpiry} />}
          {completionCount !== null && completionCount !== undefined && (
            <p className="game-intro__completed">{completionCount} completed globally</p>
          )}
        </div>
      </div>
      <h1 data-testid="game-heading" id={titleId}>
        {title}
      </h1>
      <p className="lede">{description}</p>
      {navigation}
      <div className="game-intro__controls">
        {difficulty}
        <GameStreak family={family} />
      </div>
      {reserveInputSlot ? <div className="game-intro__input-slot">{input}</div> : input}
      {status}
    </section>
  );
}
