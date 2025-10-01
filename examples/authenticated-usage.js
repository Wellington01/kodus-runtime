const axios = require('axios')

const API_BASE = 'http://localhost:3201/api'

// Exemplo completo de uso da API com autenticação
async function demoAuthenticatedAPI() {
  try {
    console.log('🚀 Iniciando demonstração da API autenticada\n')

    // 1. Login
    console.log('1. Fazendo login...')
    const loginResponse = await axios.post(`${API_BASE}/auth/login`, {
      email: 'admin@kodus.dev',
      password: 'admin123'
    })

    const { accessToken, refreshToken, user } = loginResponse.data
    console.log('✅ Login realizado com sucesso!')
    console.log(`👤 Usuário: ${user.name} (${user.role})`)
    console.log(`🔑 Access Token: ${accessToken.substring(0, 20)}...`)
    console.log(`🔄 Refresh Token: ${refreshToken.substring(0, 20)}...\n`)

    // Configurar axios com token
    const authAxios = axios.create({
      baseURL: API_BASE,
      headers: {
        'Authorization': `Bearer ${accessToken}`,
        'Content-Type': 'application/json'
      }
    })

    // 2. Criar um evento
    console.log('2. Criando um evento...')
    const eventResponse = await authAxios.post('/events', {
      payload: {
        userId: user.id,
        action: 'demo_authenticated_usage',
        timestamp: new Date().toISOString()
      },
      source: 'demo-script',
      priority: 1,
      userId: user.id,
      correlationId: `session-${Date.now()}`,
      tags: {
        demo: 'true',
        authenticated: 'true',
        environment: 'development'
      }
    })

    console.log('✅ Evento criado com sucesso!')
    console.log(`🆔 ID do evento: ${eventResponse.data.eventId}`)
    console.log(`📝 Payload:`, JSON.stringify(eventResponse.data, null, 2))

    // 3. Buscar eventos por source
    console.log('\n3. Buscando eventos por source...')
    const eventsResponse = await authAxios.get('/events/demo-script')
    console.log(`✅ Encontrados ${eventsResponse.data.events.length} eventos`)
    console.log('📋 Último evento:', JSON.stringify(eventsResponse.data.events[0], null, 2))

    // 4. Ver estatísticas
    console.log('\n4. Verificando estatísticas...')
    const statsResponse = await authAxios.get('/events/stats')
    console.log('📊 Estatísticas:', JSON.stringify(statsResponse.data.stats, null, 2))

    // 5. Ver informações do usuário atual
    console.log('\n5. Verificando informações do usuário...')
    const userResponse = await authAxios.get('/auth/me')
    console.log('👤 Informações do usuário:', JSON.stringify(userResponse.data.user, null, 2))

    // 6. Demonstrar refresh token (opcional)
    console.log('\n6. Demonstrando refresh token...')
    const refreshResponse = await axios.post(`${API_BASE}/auth/refresh`, {
      refreshToken: refreshToken
    })
    console.log('✅ Token renovado com sucesso!')
    console.log(`🔑 Novo access token: ${refreshResponse.data.tokens.accessToken.substring(0, 20)}...`)

    console.log('\n🎉 Demonstração concluída com sucesso!')
    console.log('\n💡 Dicas:')
    console.log('- Tokens expiram em 15 minutos (access) e 7 dias (refresh)')
    console.log('- Use o refresh token para renovar o access token automaticamente')
    console.log('- Todas as rotas críticas requerem autenticação')

  } catch (error) {
    console.error('❌ Erro na demonstração:', error.response?.data || error.message)

    if (error.response?.status === 401) {
      console.log('\n💡 Dica: Verifique se o token não expirou. Use /auth/refresh para renovar.')
    } else if (error.response?.status === 403) {
      console.log('\n💡 Dica: Verifique se você tem permissões suficientes para esta operação.')
    }
  }
}

// Executar demonstração
if (require.main === module) {
  demoAuthenticatedAPI()
}

module.exports = { demoAuthenticatedAPI }
