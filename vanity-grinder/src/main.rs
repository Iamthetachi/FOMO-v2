use anyhow::{anyhow, Result};
use clap::Parser;
use log::{info, warn};
use parking_lot::RwLock;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signer::keypair::Keypair;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Vanity suffix to search for (default: "fomo")
    #[arg(long, default_value = "fomo")]
    suffix: String,

    /// Number of threads to use (default: number of CPUs)
    #[arg(long)]
    threads: Option<usize>,

    /// Pool size of pre-generated vanity addresses (default: 10)
    #[arg(long, default_value = "10")]
    pool_size: usize,

    /// Whether to run the server mode for on-demand grind requests
    #[arg(long)]
    server: bool,

    /// Server port (default: 3030)
    #[arg(long, default_value = "3030")]
    port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VanityKeypair {
    pub public_key: String,
    pub secret_key: Vec<u8>,
    pub created_at: i64,
}

pub struct VanityGrinder {
    suffix: String,
    attempts: Arc<AtomicU64>,
    pool: Arc<RwLock<Vec<VanityKeypair>>>,
    pool_size: usize,
    threads: usize,
}

impl VanityGrinder {
    pub fn new(suffix: String, pool_size: usize, threads: Option<usize>) -> Self {
        let num_threads = threads.unwrap_or_else(num_cpus::get);
        VanityGrinder {
            suffix,
            attempts: Arc::new(AtomicU64::new(0)),
            pool: Arc::new(RwLock::new(Vec::new())),
            pool_size,
            threads: num_threads,
        }
    }

    /// Check if a pubkey ends with the vanity suffix
    fn matches_suffix(pubkey: &Pubkey, suffix: &str) -> bool {
        let encoded = bs58::encode(pubkey.as_ref()).into_string();
        encoded.ends_with(suffix)
    }

    /// Grind a single vanity keypair
    fn grind_one(suffix: &str) -> VanityKeypair {
        loop {
            let keypair = Keypair::new();
            if Self::matches_suffix(&keypair.pubkey(), suffix) {
                let encoded = bs58::encode(keypair.pubkey().as_ref()).into_string();
                info!("Found vanity keypair: {}", encoded);
                return VanityKeypair {
                    public_key: encoded,
                    secret_key: keypair.to_bytes().to_vec(),
                    created_at: chrono::Local::now().timestamp(),
                };
            }
        }
    }

    /// Start grinding in the background to maintain the pool
    pub fn start_grinding(&self) {
        let suffix = self.suffix.clone();
        let pool = Arc::clone(&self.pool);
        let pool_size = self.pool_size;
        let threads = self.threads;
        let attempts = Arc::clone(&self.attempts);

        std::thread::spawn(move || {
            loop {
                // Check if pool needs more keypairs
                {
                    let current_pool = pool.read();
                    if current_pool.len() >= pool_size {
                        std::thread::sleep(std::time::Duration::from_secs(1));
                        continue;
                    }
                }

                // Generate keypairs in parallel
                let needed = pool_size - pool.read().len();
                info!("Pool depleted, generating {} vanity keypairs...", needed);

                let start = Instant::now();
                let new_keypairs: Vec<VanityKeypair> = (0..needed)
                    .into_par_iter()
                    .map(|_| {
                        Self::grind_one(&suffix)
                    })
                    .collect();

                let elapsed = start.elapsed();
                info!(
                    "Generated {} keypairs in {:.2}s ({:.0} kps)",
                    needed,
                    elapsed.as_secs_f64(),
                    needed as f64 / elapsed.as_secs_f64() / 1000.0
                );

                // Add to pool
                {
                    let mut pool_mut = pool.write();
                    pool_mut.extend(new_keypairs);
                }
            }
        });
    }

    /// Get a pre-generated vanity keypair from the pool
    pub fn get_keypair(&self) -> Result<VanityKeypair> {
        let mut pool = self.pool.write();
        pool.pop().ok_or_else(|| anyhow!("No vanity keypairs available in pool"))
    }

    /// Get pool statistics
    pub fn stats(&self) -> (usize, u64) {
        (self.pool.read().len(), self.attempts.load(Ordering::Relaxed))
    }

    /// Manually generate a vanity keypair (blocking)
    pub fn generate_blocking(&self) -> VanityKeypair {
        let start = Instant::now();
        let keypair = Self::grind_one(&self.suffix);
        let elapsed = start.elapsed();
        info!(
            "Generated vanity keypair in {:.2}s",
            elapsed.as_secs_f64()
        );
        keypair
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();
    let grinder = Arc::new(VanityGrinder::new(args.suffix.clone(), args.pool_size, args.threads));

    // Validate suffix
    if args.suffix.len() < 2 {
        return Err(anyhow!(
            "Suffix must be at least 2 characters (requested: {})",
            args.suffix
        ));
    }

    info!("Starting vanity grinder for suffix: '{}'", args.suffix);
    info!("Using {} threads", grinder.threads);
    info!("Target pool size: {}", args.pool_size);

    // Start background grinding
    grinder.start_grinding();

    if args.server {
        // Start HTTP server mode
        info!("Starting server on 0.0.0.0:{}", args.port);
        run_server(grinder, args.port).await?;
    } else {
        // Generate one keypair and exit
        let keypair = grinder.generate_blocking();
        println!("{}", serde_json::to_string_pretty(&keypair)?);
    }

    Ok(())
}

async fn run_server(grinder: Arc<VanityGrinder>, port: u16) -> Result<()> {
    // TODO: Implement HTTP server with endpoints:
    // GET /health - server status
    // GET /stats - pool statistics
    // POST /grind - request a vanity keypair from pool
    // POST /grind/blocking - generate immediately

    info!("Server mode not yet implemented");
    Ok(())
}

mod chrono {
    use std::time::{SystemTime, UNIX_EPOCH};

    pub struct Local;

    impl Local {
        pub fn now() -> DateTime {
            let duration = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap();
            DateTime {
                timestamp: duration.as_secs() as i64,
            }
        }
    }

    pub struct DateTime {
        pub timestamp: i64,
    }

    impl DateTime {
        pub fn timestamp(&self) -> i64 {
            self.timestamp
        }
    }
}

mod num_cpus {
    pub fn get() -> usize {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    }
}
