import { FaArrowLeft } from "react-icons/fa6";
import { useLocation, useNavigate } from "react-router-dom";

export function BackButton({ fallback = "/" }: { fallback?: string }) {
  const navigate = useNavigate();
  const location = useLocation();

  const goBack = () => {
    const historyIndex = window.history.state?.idx;
    // Daily date arrows count their steps so Back leaves the game instead of replaying past days
    const dateSteps = (location.state as { gameDateSteps?: number } | null)?.gameDateSteps ?? 0;
    if (typeof historyIndex === "number" && historyIndex > dateSteps) {
      navigate(-(dateSteps + 1));
      return;
    }

    navigate(fallback, { replace: true });
  };

  return (
    <button aria-label="Go back" className="eyebrow-back" onClick={goBack} type="button">
      <FaArrowLeft aria-hidden="true" />
    </button>
  );
}
