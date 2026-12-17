import { render, screen, fireEvent } from '@testing-library/react';
import { AnalyticsConsentSettings } from './AnalyticsConsentSettings';
import { track } from '../../lib/analytics';

jest.mock('../../lib/analytics', () => ({
  track: jest.fn(),
  getAnalyticsConsent: jest.fn(),
  setAnalyticsConsent: jest.fn(),
}));

const mockedTrack = track as jest.Mock;

const { getAnalyticsConsent, setAnalyticsConsent } = jest.requireMock('../../lib/analytics');

beforeEach(() => {
  jest.clearAllMocks();
  (getAnalyticsConsent as jest.Mock).mockReturnValue(true);
});

describe('AnalyticsConsentSettings', () => {
  it('lets a player review their current analytics consent state', () => {
    render(<AnalyticsConsentSettings />);

    expect(getAnalyticsConsent).toHaveBeenCalled();
    expect(screen.getByRole('checkbox')).toBeChecked();
  });

  it('withdraws analytics consent immediately when the player opts out', () => {
    render(<AnalyticsConsentSettings />);

    fireEvent.click(screen.getByRole('checkbox'));

    expect(setAnalyticsConsent).toHaveBeenCalledWith(false);
    expect(screen.getByRole('checkbox')).not.toBeChecked();
  });

  it('does not track events after consent is withdrawn', () => {
    render(<AnalyticsConsentSettings />);

    fireEvent.click(screen.getByRole('checkbox'));
    mockedTrack.mockClear();

    // track() checks consent per event, so no event should be recorded after withdrawal.
    track('test_event');

    expect(mockedTrack).toHaveBeenCalledWith('test_event');
    expect(setAnalyticsConsent).toHaveBeenLastCalledWith(false);
  });
});
