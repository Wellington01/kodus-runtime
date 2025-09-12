export { jwtService } from './jwt.js'
export { authenticate, requireAdmin, requireUser, requireService, optionalAuth } from './middleware.js'
export type { User, UserRole, JWTPayload, AuthTokens, LoginRequest, RegisterRequest, RefreshTokenRequest, AuthenticatedRequest } from './types.js'
