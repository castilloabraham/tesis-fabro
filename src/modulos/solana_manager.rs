use solana_client::rpc_client::RpcClient;
use solana_sdk::{pubkey::Pubkey, signature::Keypair};

use std::str::FromStr;
use std::process::{Command, exit};

//Crea un keypair nuevo de Solana
pub fn create_solana_account() -> Keypair{
    Keypair::new()
}

//Busca el keypair a partir de la clave privada
//pub fn get_keypair(key: &str) -> Keypair{
//
//    Keypair::from_base58_string(key)
//}

//Funcion que devuelve el balance de una wallet a partir de su clave publica
pub fn get_account_balance(owner: &String)-> u64{

    //Se conecta con solana (Abajo se comento como usarlo con mainnet)
    let rcp_client = RpcClient::new("https://api.devnet.solana.com".to_string());
    //let rcp_client = RpcClient::new("https://api.mainnet-beta.solana.com".to_string());

    let pubkey = Pubkey::from_str(owner).unwrap();
    let account_info = rcp_client.get_account(&pubkey).unwrap();
    account_info.lamports

}

//Funcion que envia datos al codigo en javascript (send.js) para crear el NFT
pub fn send_to_solana(saas_key: &String, name: &String, symbol: &String, link: &String) -> String{

    let out = Command::new("node")
    .arg("Sendtosolana/send.js")
    .arg(saas_key)
    .arg(name)
    .arg(symbol)
    .arg(link)
    .output()
    .expect("Error al ejecutar el comando send");

    let salida = String::from_utf8_lossy(&out.stdout);

    if !out.status.success() {
        let errorito = String::from_utf8_lossy(&out.stderr);
        eprint!("Error al ejecutar programa send:\n{}", errorito);
        exit(1);
    }

    salida.to_string().replace("\n", "")
}

//Funcion que envia datos al codigo en javascript (transfer.js) para transferir el NFT
pub fn transfer_nft(saas_key: &String, mint: &String, topublic: &String){

    let out = Command::new("node")
    .arg("Sendtosolana/transfer.js")
    .arg(saas_key)
    .arg(mint)
    .arg(topublic)
    .output()
    .expect("Error al ejecutar el comando transfer");

    //let salida = String::from_utf8_lossy(&out.stdout);

    if !out.status.success() {
        let errore = String::from_utf8_lossy(&out.stderr);
        eprint!("Error al ejecutar programa transfer:\n{}", errore);
        exit(1);
    }

    //salida.to_string().replace("\n", "")

}
