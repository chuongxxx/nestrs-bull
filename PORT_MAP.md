# Port Map

Upstream root: `bull-upstream/packages/bull/lib`

| Upstream | Rust |
| --- | --- |
| `index.ts` | `src/lib.rs` |
| `bull.constants.ts` | `src/bull_constants.rs` |
| `bull-metadata.accessor.ts` | `src/bull_metadata_accessor.rs` |
| `bull.explorer.ts` | `src/bull_explorer.rs` |
| `bull.module.ts` | `src/bull_module.rs` |
| `bull.providers.ts` | `src/bull_providers.rs` |
| `bull.types.ts` | `src/bull_types.rs` |
| `decorators/index.ts` | `src/decorators/mod.rs` |
| `decorators/inject-queue.decorator.ts` | `src/decorators/inject_queue_decorator.rs` |
| `decorators/process.decorator.ts` | `src/decorators/process_decorator.rs` |
| `decorators/processor.decorator.ts` | `src/decorators/processor_decorator.rs` |
| `decorators/queue-hooks.decorators.ts` | `src/decorators/queue_hooks_decorators.rs` |
| `enums/index.ts` | `src/enums/mod.rs` |
| `enums/bull-queue-events.enum.ts` | `src/enums/bull_queue_events_enum.rs` |
| `enums/bull-queue-global-events.enum.ts` | `src/enums/bull_queue_global_events_enum.rs` |
| `interfaces/index.ts` | `src/interfaces/mod.rs` |
| `interfaces/bull.interfaces.ts` | `src/interfaces/bull_interfaces.rs` |
| `interfaces/bull-module-options.interface.ts` | `src/interfaces/bull_module_options_interface.rs` |
| `interfaces/shared-bull-config.interface.ts` | `src/interfaces/shared_bull_config_interface.rs` |
| `utils/index.ts` | `src/utils/mod.rs` |
| `utils/get-queue-options-token.util.ts` | `src/utils/get_queue_options_token_util.rs` |
| `utils/get-shared-config-token.util.ts` | `src/utils/get_shared_config_token_util.rs` |
| `utils/is-advanced-processor.util.ts` | `src/utils/is_advanced_processor_util.rs` |
| `utils/is-advanced-separate-processor.util.ts` | `src/utils/is_advanced_separate_processor_util.rs` |
| `utils/is-processor-callback.util.ts` | `src/utils/is_processor_callback_util.rs` |
| `utils/is-separate-processor.util.ts` | `src/utils/is_separate_processor_util.rs` |

Shared upstream root: `bull-upstream/packages/bull-shared/lib`

| Upstream | Rust |
| --- | --- |
| `bull.tokens.ts` | `src/bull_tokens.rs` |
| `bull.messages.ts` | `src/bull_messages.rs` |
| `utils/get-queue-token.util.ts` | `src/utils/get_queue_token_util.rs` |
| `helpers/create-conditional-dep-holder.helper.ts` | `src/helpers/create_conditional_dep_holder_helper.rs` |
| `errors/missing-shared-bull-config.error.ts` | `src/errors/missing_shared_bull_config_error.rs` |
