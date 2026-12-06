import { useCallback, useEffect, useState } from "react";
import { getSurveyState, markSurveySeen, submitSurveyVote } from "../lib/ipc";
import type { SurveyChoice, SurveyState } from "../lib/types";

export function useSurvey() {
  const [state, setState] = useState<SurveyState | null>(null);
  const [loading, setLoading] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async (silent = false): Promise<SurveyState | null> => {
    setLoading(true);
    if (!silent) setError(null);
    try {
      const next = await getSurveyState();
      setState(next);
      setError(null);
      return next;
    } catch (e) {
      if (!silent) {
        setError(e instanceof Error ? e.message : String(e));
      }
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void refresh(true);
    }, 600);
    return () => window.clearTimeout(timer);
  }, [refresh]);

  const markSeen = useCallback(async () => {
    setState((prev) =>
      prev ? { ...prev, seen: true, shouldAutoPopup: false } : prev,
    );
    try {
      await markSurveySeen();
    } catch {
      // Non-fatal: local file write failure should not block closing the popup
    }
  }, []);

  const submit = useCallback(async (choice: SurveyChoice): Promise<SurveyState | null> => {
    setSubmitting(true);
    setError(null);
    try {
      const next = await submitSurveyVote(choice);
      setState(next);
      return next;
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      return null;
    } finally {
      setSubmitting(false);
    }
  }, []);

  const clearError = useCallback(() => setError(null), []);

  return { state, loading, submitting, error, refresh, submit, markSeen, clearError };
}
