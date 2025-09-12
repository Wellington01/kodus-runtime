import { Elysia } from 'elysia'
import { jwtService } from '@kodus/auth'
import { userService } from '../services/userService.js'
import { logger } from '@kodus/config'
import { LoginRequest, RegisterRequest, RefreshTokenRequest } from '@kodus/auth'

export const authRoutes = new Elysia({ prefix: '/auth' })

  // POST /auth/register - Register new user
  .post('/register', async ({ body, set }) => {
    try {
      const { email, password, name } = body as RegisterRequest

      // Basic validation
      if (!email || !password || !name) {
        set.status = 400
        return {
          success: false,
          error: 'Email, password and name are required'
        }
      }

      if (password.length < 6) {
        set.status = 400
        return {
          success: false,
          error: 'Password must be at least 6 characters long'
        }
      }

      // Create user
      const user = await userService.create({ email, password, name })

      // Generate tokens
      const tokens = jwtService.generateTokens(user)

      logger.info('User registered successfully', {
        userId: user.id,
        email: user.email
      })

      set.status = 201
      return {
        success: true,
        user: {
          id: user.id,
          email: user.email,
          name: user.name,
          role: user.role
        },
        tokens
      }
    } catch (error: any) {
      logger.error('User registration failed', error, { email: (body as any)?.email })

      if (error.message === 'User already exists') {
        set.status = 409
        return {
          success: false,
          error: 'User already exists'
        }
      }

      set.status = 500
      return {
        success: false,
        error: 'Registration failed'
      }
    }
  })

  // POST /auth/login - Login user
  .post('/login', async ({ body, set }) => {
    try {
      const { email, password } = body as LoginRequest

      if (!email || !password) {
        set.status = 400
        return {
          success: false,
          error: 'Email and password are required'
        }
      }

      // Validate credentials
      const user = await userService.validateCredentials(email, password)

      if (!user) {
        set.status = 401
        return {
          success: false,
          error: 'Invalid credentials'
        }
      }

      if (!user.isActive) {
        set.status = 403
        return {
          success: false,
          error: 'Account is inactive'
        }
      }

      // Generate tokens
      const tokens = jwtService.generateTokens(user)

      logger.info('User logged in successfully', {
        userId: user.id,
        email: user.email
      })

      return {
        success: true,
        user: {
          id: user.id,
          email: user.email,
          name: user.name,
          role: user.role
        },
        tokens
      }
    } catch (error: any) {
      logger.error('User login failed', error, { email: (body as any)?.email })

      set.status = 500
      return {
        success: false,
        error: 'Login failed'
      }
    }
  })

  // POST /auth/refresh - Refresh access token
  .post('/refresh', async ({ body, set }) => {
    try {
      const { refreshToken } = body as RefreshTokenRequest

      if (!refreshToken) {
        set.status = 400
        return {
          success: false,
          error: 'Refresh token is required'
        }
      }

      // Verify refresh token
      const { userId } = jwtService.verifyRefreshToken(refreshToken)

      // Get user
      const user = await userService.findById(userId)

      if (!user) {
        set.status = 401
        return {
          success: false,
          error: 'User not found'
        }
      }

      if (!user.isActive) {
        set.status = 403
        return {
          success: false,
          error: 'Account is inactive'
        }
      }

      // Generate new tokens
      const tokens = jwtService.generateTokens(user)

      logger.info('Token refreshed successfully', { userId: user.id })

      return {
        success: true,
        tokens
      }
    } catch (error: any) {
      logger.error('Token refresh failed', error)

      if (error.message === 'Refresh token expired') {
        set.status = 401
        return {
          success: false,
          error: 'Refresh token expired',
          code: 'REFRESH_TOKEN_EXPIRED'
        }
      }

      set.status = 401
      return {
        success: false,
        error: 'Invalid refresh token'
      }
    }
  })

  // GET /auth/me - Get current user info (protected route)
  .get('/me', async ({ user, set }) => {
    if (!user) {
      set.status = 401
      return {
        success: false,
        error: 'Not authenticated'
      }
    }

    return {
      success: true,
      user: {
        id: user.id,
        email: user.email,
        name: user.name,
        role: user.role,
        isActive: user.isActive,
        createdAt: user.createdAt,
        updatedAt: user.updatedAt
      }
    }
  })

  // POST /auth/logout - Logout (client-side token removal)
  .post('/logout', ({ set }) => {
    // In a real implementation, you might want to blacklist tokens
    // For now, just return success (client removes tokens)

    set.status = 200
    return {
      success: true,
      message: 'Logged out successfully'
    }
  })
