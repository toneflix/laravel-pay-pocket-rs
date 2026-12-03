use laravel::config::Env;

/// The package configuration, the counterpart of the PHP package's `config/pay-pocket.php` and
/// published `WalletEnums`.
///
/// Override it in your application's `with_config` callback:
///
/// ```ignore
/// config.section_mut::<pay_pocket::PayPocketConfig>().reference_prefix = "PP-".into();
/// ```
#[derive(Debug, Clone)]
pub struct PayPocketConfig {
    /// The wallet types, highest payment priority first. `PAY_POCKET_WALLETS` sets it as a
    /// comma separated list.
    pub wallets: Vec<String>,
    /// The prefix of every log reference. `PAY_POCKET_REFERENCE_PREFIX` sets it.
    pub reference_prefix: String,
    /// The length of the random part of a log reference. `PAY_POCKET_REFERENCE_LENGTH` sets it.
    pub reference_length: usize,
    /// Generates the part of a log reference after the prefix, in place of the random string.
    pub reference_generator: Option<fn() -> String>,
}

impl Default for PayPocketConfig {
    fn default() -> Self {
        Self {
            wallets: vec!["wallet_main".into(), "wallet_escrow".into()],
            reference_prefix: String::new(),
            reference_length: 12,
            reference_generator: None,
        }
    }
}

impl PayPocketConfig {
    pub(crate) fn from_env(env: &Env) -> Self {
        let defaults = Self::default();
        let wallets = env
            .get::<String>("PAY_POCKET_WALLETS")
            .map(|list| {
                list.split(',')
                    .map(str::trim)
                    .filter(|wallet| !wallet.is_empty())
                    .map(String::from)
                    .collect::<Vec<_>>()
            })
            .filter(|wallets| !wallets.is_empty())
            .unwrap_or(defaults.wallets);

        Self {
            wallets,
            reference_prefix: env.get("PAY_POCKET_REFERENCE_PREFIX").unwrap_or_default(),
            reference_length: env
                .get("PAY_POCKET_REFERENCE_LENGTH")
                .unwrap_or(defaults.reference_length),
            reference_generator: None,
        }
    }

    /// Whether `wallet` is one of the configured wallet types.
    pub fn has_wallet(&self, wallet: &str) -> bool {
        self.wallets.iter().any(|configured| configured == wallet)
    }

    /// The payment priority of `wallet`, where `0` is charged first.
    pub fn priority(&self, wallet: &str) -> usize {
        self.wallets
            .iter()
            .position(|configured| configured == wallet)
            .unwrap_or(usize::MAX)
    }

    /// A new log reference.
    pub fn reference(&self) -> String {
        let reference = match self.reference_generator {
            Some(generate) => generate(),
            None => laravel::str::random(self.reference_length),
        };

        format!("{}{reference}", self.reference_prefix)
    }
}
