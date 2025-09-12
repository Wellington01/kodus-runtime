const { KodusRuntime, createRetryPolicy } = require('../crates/ts-addon');

async function main() {
    console.log('🚀 Iniciando Kodus Runtime...');
    
    // 1. Inicializar o runtime
    const runtime = new KodusRuntime('./data');
    console.log('✅ Runtime inicializado');
    
    // 2. Persistir eventos simples
    console.log('\n📝 Persistindo eventos...');
    
    const eventId1 = await runtime.persistEvent(
        Buffer.from('{"message": "Hello World"}'),
        'user-service'
    );
    console.log(`✅ Evento persistido com ID: ${eventId1}`);
    
    // 3. Persistir evento com metadata completa
    const eventId2 = await runtime.persistEventWithMetadata(
        Buffer.from('{"payment": {"amount": 100.50, "currency": "USD"}}'),
        'payment-service',
        2, // Priority: High
        'user-123',
        'correlation-456',
        [['environment', 'production'], ['region', 'us-east-1']]
    );
    console.log(`✅ Evento com metadata persistido com ID: ${eventId2}`);
    
    // 4. Buscar eventos por source
    console.log('\n🔍 Buscando eventos do payment-service...');
    const paymentEvents = await runtime.findEventsBySource('payment-service');
    console.log(`✅ Encontrados ${paymentEvents.length} eventos:`);
    
    paymentEvents.forEach(event => {
        console.log(`  - ID: ${event.id}`);
        console.log(`  - Source: ${event.source}`);
        console.log(`  - Priority: ${event.priority}`);
        console.log(`  - User ID: ${event.userId || 'N/A'}`);
        console.log(`  - Tags: ${JSON.stringify(event.tags)}`);
        console.log(`  - Timestamp: ${event.timestamp}`);
        console.log('');
    });
    
    // 5. Obter estatísticas
    console.log('📊 Obtendo estatísticas...');
    const stats = await runtime.getStats();
    console.log(`✅ Total de eventos: ${stats.totalEvents}`);
    console.log(`✅ Tree stats: ${stats.treeStats || 'N/A'}`);
    
    // 6. Criar e executar workflow
    console.log('\n🔄 Criando workflow...');
    const workflowId = await runtime.createWorkflow(
        'payment-processing',
        'Process payment events with validation'
    );
    console.log(`✅ Workflow criado com ID: ${workflowId}`);
    
    // 7. Executar workflow
    console.log('🔄 Executando workflow...');
    const inputEvent = {
        id: (global.crypto?.randomUUID?.() || require('crypto').randomUUID()),
        payload: Buffer.from('{"payment": {"amount": 200.00}}'),
        source: 'payment-service',
        priority: 2, // High
        userId: 'user-456',
        correlationId: 'correlation-789',
        tags: [['payment_type', 'credit_card'], ['amount', '200.00']],
        timestamp: new Date().toISOString(),
        retryCount: 0
    };
    
    try {
        const processedEvent = await runtime.executeWorkflow(workflowId, inputEvent);
        console.log('✅ Workflow executado com sucesso!');
        console.log(`  - ID processado: ${processedEvent.id}`);
        console.log(`  - Tags após processamento: ${JSON.stringify(processedEvent.tags)}`);
    } catch (error) {
        console.log(`❌ Erro no workflow: ${error.message}`);
    }
    
    // 8. Criar retry policy
    console.log('\n⚙️ Criando retry policy...');
    const retryPolicy = createRetryPolicy(3, 1000, 10000, 2.0);
    console.log('✅ Retry policy criada');
    
    console.log('\n🎉 Demonstração concluída!');
}

// Executar com tratamento de erro
main().catch(error => {
    console.error('❌ Erro:', error);
    process.exit(1);
}); 