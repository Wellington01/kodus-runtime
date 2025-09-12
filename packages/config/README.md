# @kodus/config

Shared configuration utilities for Kodus Runtime.

## Usage

```typescript
import { logger } from '@kodus/config'

// Use the logger
logger.info('Application started')
logger.error('Something went wrong', { error: 'details' })
```

## API

### Logger

A structured logger with different levels:

- `logger.info(message, meta?)`
- `logger.warn(message, meta?)`
- `logger.error(message, meta?)`
- `logger.debug(message, meta?)`

In production, only `info`, `warn`, and `error` levels are logged.
In development, all levels including `debug` are logged.
