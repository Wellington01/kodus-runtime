import { createServer } from 'http'

// Start server
const PORT = parseInt(process.env.PORT || '3000')

const server = createServer((req, res) => {
  if (req.url === '/health') {
    res.statusCode = 200
    res.setHeader('Content-Type', 'application/json')
    res.end(JSON.stringify({
      success: true,
      message: 'API is healthy',
      timestamp: new Date().toISOString()
    }))
    return
  }

  res.statusCode = 404
  res.setHeader('Content-Type', 'application/json')
  res.end(JSON.stringify({
    success: false,
    error: 'Not Found',
    timestamp: new Date().toISOString()
  }))
})

server.listen(PORT, () => {
  console.log(`🚀 Kodus Runtime API running on port ${PORT}`)
  console.log(`📊 Health check: http://localhost:${PORT}/health`)
  console.log(`⚠️  API functionality limited - using basic HTTP server`)
})
