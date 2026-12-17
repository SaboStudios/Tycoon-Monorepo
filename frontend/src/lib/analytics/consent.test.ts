import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  CONSENT_STORAGE_KEY,
  __resetConsentForTests,
  clearConsent,
  hasAnalyticsConsent,
  readConsent,
  setConsent,
  subscribeToConsent,
} from "./consent";

describe("clearConsent", () => {
  beforeEach(() => {
    __resetConsentForTests();
    window.localStorage.clear();
    delete (window as Window & { __tycoonConsent?: boolean }).__tycoonConsent;
  });

  afterEach(() => {
    __resetConsentForTests();
    window.localStorage.clear();
  });

  it("withdraws the stored decision so the banner asks again", () => {
    setConsent("granted");
    expect(readConsent()).toBe("granted");
    expect(window.localStorage.getItem(CONSENT_STORAGE_KEY)).toBe("granted");

    clearConsent();

    expect(readConsent()).toBe("unknown");
    expect(window.localStorage.getItem(CONSENT_STORAGE_KEY)).toBeNull();
  });

  it("stops telemetry immediately", () => {
    setConsent("granted");
    expect(hasAnalyticsConsent()).toBe(true);

    clearConsent();

    expect(hasAnalyticsConsent()).toBe(false);
    expect((window as Window & { __tycoonConsent?: boolean }).__tycoonConsent).toBe(false);
  });

  it("notifies subscribers when a decision is withdrawn", () => {
    const listener = vi.fn();
    const unsubscribe = subscribeToConsent(listener);
    setConsent("granted");
    listener.mockClear();

    clearConsent();

    expect(listener).toHaveBeenCalledTimes(1);
    unsubscribe();
  });

  it("does not notify when there was no decision to withdraw", () => {
    const listener = vi.fn();
    const unsubscribe = subscribeToConsent(listener);

    clearConsent();

    expect(listener).not.toHaveBeenCalled();
    unsubscribe();
  });
});
