import { KodusRuntime, createRetryPolicy, EventData, Stats } from '../crates/ts-addon';

interface PaymentEvent {
    amount: number;
    currency: string;
    paymentMethod: string;
}

interface UserEvent {
    userId: string;
    action: string;
    timestamp: string;
}

async function main() {
    console.log('🚀 Iniciando Kodus Runtime com TypeScript...');
    
    // 1. Inicializar o runtime
    const runtime = new KodusRuntime('./data');
    console.log('✅ Runtime inicializado');
    
    // 2. Função helper para criar eventos tipados
    function createPaymentEvent(payment: PaymentEvent): EventData {
        return {
            id: crypto.randomUUID(),
            payload: Buffer.from(JSON.stringify(payment)),
            source: 'payment-service',
            priority: 2, // High
            userId: payment.paymentMethod === 'credit_card' ? 'user-123' : undefined,
            correlationId: crypto.randomUUID(),
            tags: [
                ['payment_method', payment.paymentMethod],
                ['currency', payment.currency],
                ['amount', payment.amount.toString()]
            ],
            timestamp: new Date().toISOString(),
            retryCount: 0
        };
    }
    
    function createUserEvent(userEvent: UserEvent): EventData {
        return {
            id: crypto.randomUUID(),
            payload: Buffer.from(JSON.stringify(userEvent)),
            source: 'user-service',
            priority: 1, // Normal
            userId: userEvent.userId,
            correlationId: crypto.randomUUID(),
            tags: [
                ['action', userEvent.action],
                ['environment', 'production']
            ],
            timestamp: userEvent.timestamp,
            retryCount: 0
        };
    }
    
    // 3. Processar eventos de pagamento
    console.log('\n💳 Processando eventos de pagamento...');
    
    const paymentEvents: PaymentEvent[] = [
        { amount: 100.50, currency: 'USD', paymentMethod: 'credit_card' },
        { amount: 75.25, currency: 'EUR', paymentMethod: 'debit_card' },
        { amount: 200.00, currency: 'USD', paymentMethod: 'credit_card' }
    ];
    
    const paymentEventIds: string[] = [];
    
    for (const payment of paymentEvents) {
        const eventData = createPaymentEvent(payment);
        const eventId = await runtime.persistEventWithMetadata(
            eventData.payload,
            eventData.source,
            eventData.priority,
            eventData.userId,
            eventData.correlationId,
            eventData.tags
        );
        paymentEventIds.push(eventId);
        console.log(`✅ Pagamento de ${payment.amount} ${payment.currency} persistido: ${eventId}`);
    }
    
    // 4. Processar eventos de usuário
    console.log('\n👤 Processando eventos de usuário...');
    
    const userEvents: UserEvent[] = [
        { userId: 'user-123', action: 'login', timestamp: new Date().toISOString() },
        { userId: 'user-456', action: 'logout', timestamp: new Date().toISOString() },
        { userId: 'user-789', action: 'profile_update', timestamp: new Date().toISOString() }
    ];
    
    for (const userEvent of userEvents) {
        const eventData = createUserEvent(userEvent);
        const eventId = await runtime.persistEventWithMetadata(
            eventData.payload,
            eventData.source,
            eventData.priority,
            eventData.userId,
            eventData.correlationId,
            eventData.tags
        );
        console.log(`✅ Evento de usuário ${userEvent.action} persistido: ${eventId}`);
    }
    
    // 5. Buscar e analisar eventos
    console.log('\n🔍 Analisando eventos...');
    
    const paymentServiceEvents = await runtime.findEventsBySource('payment-service');
    const userServiceEvents = await runtime.findEventsBySource('user-service');
    
    console.log(`📊 Estatísticas:`);
    console.log(`  - Eventos de pagamento: ${paymentServiceEvents.length}`);
    console.log(`  - Eventos de usuário: ${userServiceEvents.length}`);
    
    // 6. Análise de eventos de pagamento
    console.log('\n💰 Análise de pagamentos:');
    const totalAmount = paymentServiceEvents.reduce((sum, event) => {
        const payment: PaymentEvent = JSON.parse(event.payload.toString());
        return sum + payment.amount;
    }, 0);
    
    console.log(`  - Total processado: $${totalAmount.toFixed(2)}`);
    
    // 7. Workflow de processamento
    console.log('\n🔄 Criando workflow de processamento...');
    const workflowId = await runtime.createWorkflow(
        'payment-validation',
        'Validate and process payment events'
    );
    
    // 8. Executar workflow em um evento
    if (paymentServiceEvents.length > 0) {
        const firstPaymentEvent = paymentServiceEvents[0];
        console.log('🔄 Executando workflow de validação...');
        
        try {
            const processedEvent = await runtime.executeWorkflow(workflowId, firstPaymentEvent);
            console.log('✅ Workflow executado com sucesso!');
            console.log(`  - Evento processado: ${processedEvent.id}`);
            console.log(`  - Tags adicionadas: ${JSON.stringify(processedEvent.tags)}`);
        } catch (error) {
            console.log(`❌ Erro no workflow: ${error.message}`);
        }
    }
    
    // 9. Estatísticas finais
    console.log('\n📊 Estatísticas finais:');
    const stats: Stats = await runtime.getStats();
    console.log(`  - Total de eventos no store: ${stats.totalEvents}`);
    console.log(`  - Tree stats: ${stats.treeStats || 'N/A'}`);
    
    // 10. Retry policy para processamento robusto
    console.log('\n⚙️ Configurando retry policy...');
    const retryPolicy = createRetryPolicy(3, 1000, 10000, 2.0);
    console.log('✅ Retry policy configurada para processamento robusto');
    
    console.log('\n🎉 Demonstração TypeScript concluída!');
}

// Executar com tratamento de erro
main().catch(error => {
    console.error('❌ Erro:', error);
    process.exit(1);
}); 