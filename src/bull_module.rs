use crate::bull_metadata_accessor::BullMetadataAccessor;
use crate::bull_providers::{BullQueue, createQueueOptionProviders, createQueueProviders};
use crate::interfaces::{
    BullModuleAsyncOptions, BullModuleOptions, BullRootModuleOptions, SharedBullAsyncConfiguration,
};
use crate::utils::{getQueueOptionsToken, getSharedConfigToken};

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct ModuleImport {
    pub token: String,
}

impl From<&str> for ModuleImport {
    fn from(token: &str) -> Self {
        Self {
            token: token.to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub inject: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum ProviderKind {
    Value(serde_json::Value),
    SharedConfig(BullRootModuleOptions),
    QueueOptions(BullModuleOptions),
    Queue(BullQueue),
    Factory { useFactory: String },
    Class { useClass: String },
    Existing { useExisting: String },
    Marker,
}

#[derive(Clone, Debug, Default)]
pub struct DynamicModule {
    pub global: bool,
    pub module: &'static str,
    pub imports: Vec<ModuleImport>,
    pub providers: Vec<Provider>,
    pub exports: Vec<Provider>,
}

pub struct BullModule;

impl BullModule {
    pub fn forRoot(bullConfig: BullRootModuleOptions) -> DynamicModule {
        Self::forRootWithKey(None, bullConfig)
    }

    pub fn forRootWithKey(
        configKey: Option<&str>,
        sharedBullConfig: BullRootModuleOptions,
    ) -> DynamicModule {
        let sharedBullConfigProvider = Provider {
            provide: getSharedConfigToken(configKey),
            kind: ProviderKind::SharedConfig(sharedBullConfig),
            inject: Vec::new(),
        };

        DynamicModule {
            global: true,
            module: "BullModule",
            imports: Vec::new(),
            providers: vec![sharedBullConfigProvider.clone()],
            exports: vec![sharedBullConfigProvider],
        }
    }

    pub fn forRootAsync(asyncBullConfig: SharedBullAsyncConfiguration) -> DynamicModule {
        Self::forRootAsyncWithKey(None, asyncBullConfig)
    }

    pub fn forRootAsyncWithKey(
        configKey: Option<&str>,
        asyncSharedBullConfig: SharedBullAsyncConfiguration,
    ) -> DynamicModule {
        let imports = Self::getUniqImportsForShared(&[asyncSharedBullConfig.clone()]);
        let providers =
            Self::createAsyncSharedConfigurationProviders(configKey, asyncSharedBullConfig.clone());
        let mut all_providers = providers.clone();
        all_providers.extend(asyncSharedBullConfig.extraProviders);

        DynamicModule {
            global: true,
            module: "BullModule",
            imports,
            providers: all_providers,
            exports: providers,
        }
    }

    pub fn registerQueue(options: Vec<BullModuleOptions>) -> DynamicModule {
        let queueProviders = createQueueProviders(options.clone());
        let queueOptionProviders = createQueueOptionProviders(options);
        let mut providers = queueOptionProviders;
        providers.extend(queueProviders.clone());

        DynamicModule {
            global: false,
            module: "BullModule",
            imports: vec![ModuleImport::from("BullModule.coreModuleDefinition")],
            providers,
            exports: queueProviders,
        }
    }

    pub fn registerQueueAsync(options: Vec<BullModuleAsyncOptions>) -> DynamicModule {
        let queue_options: Vec<BullModuleOptions> = options
            .iter()
            .map(|option| BullModuleOptions {
                name: option.name.clone(),
                configKey: option.configKey.clone(),
                ..BullModuleOptions::default()
            })
            .collect();
        let queueProviders = createQueueProviders(queue_options);
        let imports = Self::getUniqImports(&options);
        let mut providers = Vec::new();

        for option in &options {
            providers.extend(Self::createAsyncProviders(option.clone()));
        }
        providers.extend(queueProviders.clone());
        providers.extend(
            options
                .into_iter()
                .flat_map(|option| option.extraProviders)
                .collect::<Vec<_>>(),
        );

        DynamicModule {
            global: false,
            module: "BullModule",
            imports: imports
                .into_iter()
                .chain([ModuleImport::from("BullModule.coreModuleDefinition")])
                .collect(),
            providers,
            exports: queueProviders,
        }
    }

    pub fn coreModuleDefinition() -> DynamicModule {
        DynamicModule {
            global: true,
            module: "BullModule",
            imports: vec![ModuleImport::from("DiscoveryModule")],
            providers: vec![
                Provider {
                    provide: "BullExplorer".to_string(),
                    kind: ProviderKind::Marker,
                    inject: Vec::new(),
                },
                Provider {
                    provide: "BullMetadataAccessor".to_string(),
                    kind: ProviderKind::Value(serde_json::json!({
                        "metadataKeys": BullMetadataAccessor::metadata_keys()
                    })),
                    inject: Vec::new(),
                },
            ],
            exports: Vec::new(),
        }
    }

    fn createAsyncProviders(options: BullModuleAsyncOptions) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory.is_some() {
            return vec![Self::createAsyncOptionsProvider(options)];
        }
        if options.useClass.is_none() {
            return createQueueOptionProviders(vec![BullModuleOptions {
                name: options.name,
                configKey: options.configKey,
                ..BullModuleOptions::default()
            }]);
        }
        let useClass = options.useClass.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider {
                provide: useClass.clone(),
                kind: ProviderKind::Class { useClass },
                inject: Vec::new(),
            },
        ]
    }

    fn createAsyncOptionsProvider(asyncOptions: BullModuleAsyncOptions) -> Provider {
        Provider {
            provide: getQueueOptionsToken(asyncOptions.name.as_deref()),
            kind: asyncOptions
                .useFactory
                .as_ref()
                .map(|_| ProviderKind::Factory {
                    useFactory: "BullModuleAsyncOptions.useFactory".to_string(),
                })
                .or_else(|| {
                    asyncOptions
                        .useExisting
                        .clone()
                        .map(|useExisting| ProviderKind::Existing { useExisting })
                })
                .unwrap_or_else(|| ProviderKind::Class {
                    useClass: asyncOptions.useClass.clone().unwrap_or_default(),
                }),
            inject: asyncOptions.inject,
        }
    }

    fn createAsyncSharedConfigurationProviders(
        configKey: Option<&str>,
        options: SharedBullAsyncConfiguration,
    ) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory.is_some() {
            return vec![Self::createAsyncSharedConfigurationProvider(
                configKey, options,
            )];
        }
        let useClass = options.useClass.clone().unwrap_or_default();
        vec![
            Self::createAsyncSharedConfigurationProvider(configKey, options),
            Provider {
                provide: useClass.clone(),
                kind: ProviderKind::Class { useClass },
                inject: Vec::new(),
            },
        ]
    }

    fn createAsyncSharedConfigurationProvider(
        configKey: Option<&str>,
        options: SharedBullAsyncConfiguration,
    ) -> Provider {
        Provider {
            provide: getSharedConfigToken(configKey),
            kind: options
                .useFactory
                .as_ref()
                .map(|_| ProviderKind::Factory {
                    useFactory: "SharedBullAsyncConfiguration.useFactory".to_string(),
                })
                .or_else(|| {
                    options
                        .useExisting
                        .clone()
                        .map(|useExisting| ProviderKind::Existing { useExisting })
                })
                .unwrap_or_else(|| ProviderKind::Class {
                    useClass: options.useClass.clone().unwrap_or_default(),
                }),
            inject: options.inject,
        }
    }

    fn getUniqImports(options: &[BullModuleAsyncOptions]) -> Vec<ModuleImport> {
        unique_imports(options.iter().flat_map(|option| option.imports.clone()))
    }

    fn getUniqImportsForShared(options: &[SharedBullAsyncConfiguration]) -> Vec<ModuleImport> {
        unique_imports(options.iter().flat_map(|option| option.imports.clone()))
    }
}

fn unique_imports(imports: impl Iterator<Item = ModuleImport>) -> Vec<ModuleImport> {
    let mut result = Vec::new();
    for import in imports {
        if !result.iter().any(|seen: &ModuleImport| seen == &import) {
            result.push(import);
        }
    }
    result
}
