import { AppLoggerService } from './app-logger.service';

describe('AppLoggerService.scrub', () => {
  let logger: AppLoggerService;

  beforeEach(() => {
    logger = new AppLoggerService();
  });

  it('redacts password, newPassword, token, and authorization keys', () => {
    const result = logger.scrub({
      password: 'secret-password',
      newPassword: 'secret-new-password',
      token: 'secret-token',
      authorization: 'Bearer secret-auth',
      safe: 'visible',
    });

    expect(result.password).not.toBe('secret-password');
    expect(result.newPassword).not.toBe('secret-new-password');
    expect(result.token).not.toBe('secret-token');
    expect(result.authorization).not.toBe('Bearer secret-auth');
    expect(result.safe).toBe('visible');
  });

  it('masks email addresses in string values', () => {
    const result = logger.scrub({
      message: 'contact user@domain for help',
    });

    expect(result.message).toBe('contact u***@domain for help');
  });

  it('masks emails nested in structured metadata', () => {
    const result = logger.scrub({
      user: { email: 'alice@example.com' },
      list: ['bob@example.com'],
    });

    expect(result.user.email).toBe('a***@example.com');
    expect(result.list[0]).toBe('b***@example.com');
  });
});
