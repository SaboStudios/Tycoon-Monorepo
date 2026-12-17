import { classifyHttpRouteGroup } from './route-group';

describe('classifyHttpRouteGroup', () => {
  it('classifies paths containing an /admin/ segment as admin', () => {
    expect(classifyHttpRouteGroup('/api/v1/admin/users')).toBe('admin');
    expect(classifyHttpRouteGroup('/api/v1/admin/')).toBe('admin');
    expect(classifyHttpRouteGroup('/admin/dashboard')).toBe('admin');
  });

  it('classifies scrape and health endpoints as internal', () => {
    expect(classifyHttpRouteGroup('/metrics')).toBe('internal');
    expect(classifyHttpRouteGroup('/health')).toBe('internal');
    expect(classifyHttpRouteGroup('/healthz')).toBe('internal');
    expect(classifyHttpRouteGroup('/ready')).toBe('internal');
    expect(classifyHttpRouteGroup('/live')).toBe('internal');
  });

  it('excludes internal endpoints from admin vs public traffic', () => {
    expect(classifyHttpRouteGroup('/metrics')).not.toBe('admin');
    expect(classifyHttpRouteGroup('/metrics')).not.toBe('public');
    expect(classifyHttpRouteGroup('/health')).not.toBe('admin');
    expect(classifyHttpRouteGroup('/health')).not.toBe('public');
  });

  it('classifies everything else as public', () => {
    expect(classifyHttpRouteGroup('/api/v1/users')).toBe('public');
    expect(classifyHttpRouteGroup('/api/v1/administrators')).toBe('public');
    expect(classifyHttpRouteGroup('/')).toBe('public');
    expect(classifyHttpRouteGroup('/api/v1/admin')).toBe('public');
  });
});
