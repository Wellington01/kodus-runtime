import bcrypt from 'bcrypt'
import { User, UserRole, LoginRequest, RegisterRequest } from '@kodus/auth'
import { logger } from '@kodus/config'

// In-memory user storage (substituir por banco real depois)
const users = new Map<string, User>()
const userCredentials = new Map<string, { passwordHash: string }>()

// Initialize with default admin user
const initializeDefaultUser = async () => {
  const defaultUser: User = {
    id: 'user-123',
    email: 'admin@kodus.dev',
    name: 'Admin User',
    role: UserRole.ADMIN,
    isActive: true,
    createdAt: new Date(),
    updatedAt: new Date()
  }

  const defaultPassword = 'admin123' // TODO: Usar variável de ambiente
  const passwordHash = await bcrypt.hash(defaultPassword, 10)

  users.set(defaultUser.id, defaultUser)
  userCredentials.set(defaultUser.email, { passwordHash })

  logger.info('Default admin user initialized', { email: defaultUser.email })
}

export class UserService {
  constructor() {
    initializeDefaultUser()
  }

  /**
   * Find user by ID
   */
  async findById(id: string): Promise<User | null> {
    return users.get(id) || null
  }

  /**
   * Find user by email
   */
  async findByEmail(email: string): Promise<User | null> {
    for (const user of users.values()) {
      if (user.email === email) {
        return user
      }
    }
    return null
  }

  /**
   * Create new user
   */
  async create(data: RegisterRequest): Promise<User> {
    // Check if user already exists
    const existingUser = await this.findByEmail(data.email)
    if (existingUser) {
      throw new Error('User already exists')
    }

    // Hash password
    const passwordHash = await bcrypt.hash(data.password, 10)

    // Create user
    const user: User = {
      id: `user-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
      email: data.email,
      name: data.name,
      role: UserRole.USER, // Default role
      isActive: true,
      createdAt: new Date(),
      updatedAt: new Date()
    }

    // Store user and credentials
    users.set(user.id, user)
    userCredentials.set(user.email, { passwordHash })

    logger.info('User created successfully', {
      userId: user.id,
      email: user.email,
      role: user.role
    })

    return user
  }

  /**
   * Validate user credentials
   */
  async validateCredentials(email: string, password: string): Promise<User | null> {
    const credentials = userCredentials.get(email)
    if (!credentials) {
      return null
    }

    const isValid = await bcrypt.compare(password, credentials.passwordHash)
    if (!isValid) {
      return null
    }

    return this.findByEmail(email)
  }

  /**
   * Update user
   */
  async update(id: string, updates: Partial<User>): Promise<User | null> {
    const user = users.get(id)
    if (!user) {
      return null
    }

    const updatedUser = {
      ...user,
      ...updates,
      updatedAt: new Date()
    }

    users.set(id, updatedUser)

    logger.info('User updated', {
      userId: id,
      updates: Object.keys(updates)
    })

    return updatedUser
  }

  /**
   * Delete user
   */
  async delete(id: string): Promise<boolean> {
    const user = users.get(id)
    if (!user) {
      return false
    }

    users.delete(id)
    userCredentials.delete(user.email)

    logger.info('User deleted', { userId: id, email: user.email })

    return true
  }

  /**
   * List all users (admin only)
   */
  async listAll(): Promise<User[]> {
    return Array.from(users.values())
  }

  /**
   * Deactivate user
   */
  async deactivate(id: string): Promise<User | null> {
    return this.update(id, { isActive: false })
  }

  /**
   * Activate user
   */
  async activate(id: string): Promise<User | null> {
    return this.update(id, { isActive: true })
  }
}

// Export singleton instance
export const userService = new UserService()
