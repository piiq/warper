use std::sync::{Arc, OnceLock};

pub mod registry;

pub use registry::CommandRegistry;
#[cfg(feature = "test-util")]
use warp_completion_metadata::Signature;

static GLOBAL_REGISTRY: OnceLock<Arc<CommandRegistry>> = OnceLock::new();

impl CommandRegistry {
    /// Returns a reference to a single global instance of the command registry.
    ///
    /// Runtime parsing has no bundled command catalog. Zsh supplies command
    /// completions; other shells use generic command and path suggestions.
    pub fn global_instance() -> Arc<Self> {
        GLOBAL_REGISTRY
            .get_or_init(|| Arc::new(CommandRegistry::empty()))
            .clone()
    }

    /// Returns an empty [`CommandRegistry`] that contains no signatures nor
    /// generators.
    pub fn empty() -> Self {
        CommandRegistry::new(std::collections::HashMap::new())
    }

    /// Constructs a registry from test signatures and generators.
    #[cfg(feature = "test-util")]
    pub fn new_for_test(
        signatures: impl IntoIterator<Item = Signature>,
        generators: std::collections::HashMap<
            String,
            warp_completion_metadata::DynamicCompletionData,
        >,
    ) -> Self {
        let registry = CommandRegistry::new(generators);
        signatures
            .into_iter()
            .for_each(|signature| registry.register_signature(signature));
        registry
    }
}

// We only implement Default for this in tests, as in production, we should
// always use the shared instance, but in tests, we might want to configure
// instances differently.
#[cfg(feature = "test-util")]
impl Default for CommandRegistry {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(feature = "test-util")]
pub mod testing;
