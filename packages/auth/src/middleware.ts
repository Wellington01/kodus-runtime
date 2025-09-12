import { JWTPayload, User, UserRole, AuthMiddlewareOptions } from './types.js'
import { jwtService } from './jwt.js'
import { logger } from '@kodus/config'

/**
 * Authentication middleware for protected routes
 */
export function authenticate(options: AuthMiddlewareOptions = {}) {
  return async (req: any, res: any, next: any) => {
    try {
      const authHeader = req.headers.authorization
      const token = jwtService.extractTokenFromHeader(authHeader)

      if (!token) {
        if (options.optional) {
          return next()
        }
        return res.status(401).json({
          success: false,
          error: 'No token provided'
        })
      }

      // Verify token
      const payload = jwtService.verifyAccessToken(token)

      // Get user from database (placeholder - será implementado)
      const user = await getUserById(payload.userId)

      if (!user) {
        return res.status(401).json({
          success: false,
          error: 'User not found'
        })
      }

      if (!user.isActive && options.requireActive !== false) {
        return res.status(403).json({
          success: false,
          error: 'User account is inactive'
        })
      }

      // Check roles if specified
      if (options.roles && options.roles.length > 0) {
        if (!jwtService.hasRole(user.role, options.roles)) {
          return res.status(403).json({
            success: false,
            error: 'Insufficient permissions'
          })
        }
      }

      // Attach user to request
      req.user = user
      req.userId = user.id

      logger.info('Authentication successful', {
        userId: user.id,
        email: user.email,
        role: user.role
      })

      next()
    } catch (error: any) {
      logger.error('Authentication failed', error, {
        token: req.headers.authorization ? '[PRESENT]' : '[MISSING]',
        path: req.path,
        method: req.method
      })

      if (error.message === 'Token expired') {
        return res.status(401).json({
          success: false,
          error: 'Token expired',
          code: 'TOKEN_EXPIRED'
        })
      }

      return res.status(401).json({
        success: false,
        error: 'Invalid token'
      })
    }
  }
}

/**
 * Admin-only middleware
 */
export function requireAdmin() {
  return authenticate({
    roles: [UserRole.ADMIN],
    requireActive: true
  })
}

/**
 * User middleware (any authenticated user)
 */
export function requireUser() {
  return authenticate({
    roles: [UserRole.USER, UserRole.ADMIN],
    requireActive: true
  })
}

/**
 * Service middleware (for API-to-API communication)
 */
export function requireService() {
  return authenticate({
    roles: [UserRole.SERVICE, UserRole.ADMIN],
    requireActive: true
  })
}

/**
 * Optional authentication middleware
 */
export function optionalAuth() {
  return authenticate({ optional: true })
}

// Placeholder function - será substituída pelo sistema real de usuários
async function getUserById(userId: string): Promise<User | null> {
  // TODO: Implementar busca real no banco de dados
  // Por enquanto, retorna usuário mock
  if (userId === 'user-123') {
    return {
      id: 'user-123',
      email: 'admin@kodus.dev',
      name: 'Admin User',
      role: UserRole.ADMIN,
      isActive: true,
      createdAt: new Date(),
      updatedAt: new Date()
    }
  }

  return null
}
