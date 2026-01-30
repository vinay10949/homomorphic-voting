use yew::prelude::*;
use num_bigint::BigInt;
use num_traits::{One, Zero};
use rand::Rng;

// Import from our local crate
use voting_system::crypto::{make_g, multiply_all};
use voting_system::params::get_g_p;
use voting_system::vote::{calc_y_capital, get_vote};


fn make_secret() -> BigInt {
    let mut rng = rand::thread_rng();
    let x: u64 = rng.gen_range(1..1_000_000_000); 
    BigInt::from(x)
}

#[derive(Clone, PartialEq)]
struct Voter {
    id: usize,
    secret: BigInt,
    public: BigInt,
    vote_input: String,
    encrypted_vote: Option<BigInt>,
}

#[function_component(App)]
fn app() -> Html {
    // State
    let voters = use_state(|| Vec::<Voter>::new());
    let logs = use_state(|| Vec::<String>::new());
    let tally_result = use_state(|| Option::<u32>::None);
    // get_Params from voting_system returns (BigInt, BigInt)
    let (g, p) = &*use_memo((), |_| get_g_p("512"));

    // Helper to log
    let add_log = {
        let logs = logs.clone();
        move |msg: String| {
            let mut new_logs = (*logs).clone();
            new_logs.push(msg);
            logs.set(new_logs);
        }
    };

    // Initialize 3 voters on startup
    {
        let voters = voters.clone();
        let g = g.clone();
        let p = p.clone();
        let add_log = add_log.clone();
        
        use_effect_with((), move |_| {
            if voters.is_empty() {
                let mut initial_voters = Vec::new();
                for i in 1..=3 {
                    let secret = make_secret();
                    let public = make_g(&g, &secret.to_string(), &p);
                    initial_voters.push(Voter {
                        id: i,
                        secret,
                        public,
                        vote_input: "0".to_string(),
                        encrypted_vote: None,
                    });
                }
                voters.set(initial_voters);
                add_log("System Initialized with 3 voters.".to_string());
                add_log(format!("Prime P (512-bit): {}...", p.to_string()[..20].to_string()));
            }
            || ()
        });
    }

    // Handlers
    let on_add_voter = {
        let voters = voters.clone();
        let g = g.clone();
        let p = p.clone();
        let add_log = add_log.clone();
        
        move |_| {
            let mut list = (*voters).clone();
            let id = list.len() + 1;
            let secret = make_secret();
            let public = make_g(&g, &secret.to_string(), &p);
            
            list.push(Voter {
                id,
                secret,
                public,
                vote_input: "0".to_string(),
                encrypted_vote: None,
            });
            voters.set(list);
            add_log(format!("Voter {} added.", id));
        }
    };

    let on_vote_change = {
        let voters = voters.clone();
        move |idx: usize, val: String| {
            let mut list = (*voters).clone();
            list[idx].vote_input = val;
            voters.set(list);
        }
    };

    let on_calculate = {
        let voters = voters.clone();
        let tally_result = tally_result.clone();
        let g = g.clone();
        let p = p.clone();
        let add_log = add_log.clone();

        move |_| {
            add_log("\n--- Starting Tally Protocol ---".to_string());
            let list = (*voters).clone();
            
            // 1. Gather all Public Keys
            let public_keys: Vec<BigInt> = list.iter().map(|v| v.public.clone()).collect();
            
            let mut new_voters = list.clone();
            let mut encrypted_votes = Vec::new();
            
            // 2. Each voter calculates Y_capital and encrypts
            for (i, v) in list.iter().enumerate() {
                // Parse vote
                let vote_val_str = &v.vote_input;
                
                add_log(format!("Voter {} calculating reconstruction key...", v.id));
                let y_cap = calc_y_capital(i, list.len(), &p, &public_keys);
                
                // Prepare vote commitment g^v
                let big_v = make_g(&g, vote_val_str, &p);

                // Calculate final encrypted vote using voting_system logic
                let enc = get_vote(&y_cap, &v.secret.to_string(), &p, &big_v);
                
                add_log(format!("Voter {} encrypted vote (Msg*Blind).", v.id));
                
                new_voters[i].encrypted_vote = Some(enc.clone());
                encrypted_votes.push(enc);
            }
            voters.set(new_voters);

            // 3. Homomorphic Addition (Product of ciphertexts)
            add_log("Aggregating encrypted votes...".to_string());
            let product = multiply_all(&encrypted_votes, &p);
            
            add_log("Product calculated. Attempting Brute-force Discrete Log...".to_string());
            
            // 4. Decrypt (Brute force for small sum)
            // g^Total = Product
            let mut found = None;
            let mut temp_g = BigInt::one(); // g^0
            
            // Try sums 0 to 1000
            for sum in 0..1000 {
                if temp_g == product {
                    found = Some(sum);
                    break;
                }
                temp_g = (temp_g * &g) % &p;
            }
            
            match found {
                Some(s) => {
                    tally_result.set(Some(s));
                    add_log(format!("SUCCESS: Discrete Log found. Total = {}", s));
                },
                None => {
                    tally_result.set(None);
                    add_log("ERROR: Could not find discrete log (Sum too large or math error)".to_string());
                }
            }
        }
    };

    html! {
        <div class="container">
            <h1>{"Homomorphic Voting"}</h1>
            <div class="subtitle">{"Privacy-preserving decentralized tallying demo"}</div>
            
            // --- Voters Card ---
            <div class="card">
                <div class="card-header">
                    <div class="card-title">{"Voters"}</div>
                    <button class="btn" onclick={on_add_voter}>{"+ Add Voter"}</button>
                </div>
                
                {
                    for voters.iter().enumerate().map(|(i, v)| {
                        let oninput = {
                            let on_vote_change = on_vote_change.clone();
                            move |e: InputEvent| {
                                let input: web_sys::HtmlInputElement = e.target_unchecked_into();
                                on_vote_change(i, input.value());
                            }
                        };
                        
                        html! {
                            <div class="voter-row">
                                <div class="voter-label">{format!("Voter {}", v.id)}</div>
                                <div>
                                    <input type="number" value={v.vote_input.clone()} {oninput} min="0" />
                                </div>
                                <div style="font-size: 0.8rem; color: #64748b;">
                                    {if v.encrypted_vote.is_some() { "🔒 Encrypted" } else { "Waiting..." }}
                                </div>
                            </div>
                        }
                    })
                }
                
                <div class="controls">
                    <button class="btn" onclick={on_calculate}>{"Calculate Tally"}</button>
                </div>
            </div>

            // --- Result Card ---
            <div class="card">
                 <div class="card-header">
                    <div class="card-title">{"Final Tally"}</div>
                </div>
                <div class="result-box">
                    <div class="result-value">
                        {
                            match *tally_result {
                                Some(v) => format!("{}", v),
                                None => "-".to_string(),
                            }
                        }
                    </div>
                    <div>{"Decrypted Total"}</div>
                </div>
            </div>

            // --- Logs ---
            <div class="log-box">
                { for logs.iter().map(|l| html! { <div>{">> "}{l}</div> }) }
            </div>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
