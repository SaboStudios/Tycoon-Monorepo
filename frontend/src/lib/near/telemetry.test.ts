import { trackNearWalletDisconnected } from "./telemetry";

describe("trackNearWalletDisconnected", () => {
  it("fires the near_wallet_disconnected event when the user signs out of their NEAR wallet", () => {
    const trackEvent = jest.fn();

    trackNearWalletDisconnected({ trackEvent });

    expect(trackEvent).toHaveBeenCalledTimes(1);
    expect(trackEvent).toHaveBeenCalledWith("near_wallet_disconnected", expect.any(Object));
  });
});
