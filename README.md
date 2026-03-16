# Tesis de Fabrizio - SaaS de NFT en Solana (Devnet)

## 📌 Descripción general
Este proyecto automatiza el mint y la transferencia de NFTs en Solana devnet usando:
- `amazon.py`: daemon Python que monitorea un bucket AWS S3 (`itbsblock`).
- `src/main.rs`: core Rust que maneja wallets de usuario y SAAS, llama a JS para mint/transfer.
- `src/Sendtosolana/send.js` y `src/Sendtosolana/transfer.js`: scripts Node.js con lógica Metaplex/SPL.

El flujo de trabajo es:
1. Usuario sube `N.M.json` a S3 (`1.1.json`, `2.1.json`, etc).
2. `amazon.py` detecta archivos nuevos y extrae campos (`user`, `name`, `symbol`, `image`).
3. Llama a Rust con datos para mint+transfer.
4. Rust crea/actualiza wallets, acuña NFT, transfiere a usuario, actualiza balances, calcula hash.
5. Python sube resultado `solana.{user}.{file}.json` con info final (`publickey`, `mint`, `image`, `hash`).

## 🧩 Componentes principales

### 1) Python: `amazon.py`
Funcionalidad:
- Monitorea S3 cada 60s.
- Mantiene `user_controler.json` con cantidad de archivos por usuario.
- Llama `cargo run -- <user> <idx> <name> <symbol> <meta> <image>` en `src/`.
- Genera JSON de resultado `solana.<user>.<idx>.json` y lo sube a S3.

Dependencias:
- `boto3` (pip)

### 2) Rust: `src/main.rs` + `src/modulos/*`
Funcionalidad:
- Administra wallets (file `src/wallets.json`).
- Crea wallet de usuario si no existe.
- Llama función `send_to_solana` y `transfer_nft` desde módulo `solana_manager`.
- Actualiza balance SAAS y wallets locales.
- Genera `hash` (archivo+imagen+wallet+mint).
- Devuelve datos a Python con separador `|`.

Dependencias (`Cargo.toml`):
- `solana-sdk`, `solana-client`, `spl-token`, `tokio`, `serde`, `serde_json`, `sha2`, etc.

### 3) Node.js: `src/Sendtosolana/send.js`, `src/Sendtosolana/transfer.js`
Funcionalidad:
- `send.js`: acuña NFT con Metaplex/UMI usando `name`, `symbol`, `meta_uri`.
- `transfer.js`: transfiere NFT desde wallet SAAS a wallet usuario (SPL Associated Token Account).

Dependencias (`package.json`):
- `@solana/web3.js`, `@solana/spl-token`, `@metaplex-foundation/umi`, `@metaplex-foundation/mpl-token-metadata`, `@metaplex-foundation/umi-bundle-defaults`.

## ⚙️ Prerrequisitos
- Rust (+ Cargo)
- Node.js + npm
- Python 3.x
- AWS CLI / credenciales AWS (bucket `itbsblock` accesible)
- Conexión internet a Solana devnet

## 🛠️ Configuración inicial

1. Clonar repositorio y abrir carpeta:
   ```powershell
   cd "c:\Users\adcd_\OneDrive\Documentos\ItBureau Studio\Tesis\tesis-de-fabrizio"
   ```
2. Instalar dependencias JS:
   ```powershell
   npm install
   ```
3. Instalar dependencias Python:
   ```powershell
   pip install boto3
   ```
4. Configurar AWS:
   ```powershell
   aws configure
   ```
5. Compilar Rust:
   ```powershell
   cargo build
   ```

## ▶️ Cómo ejecutar el sistema completo

1. Ejecutar daemon Python:
   ```powershell
   python amazon.py
   ```
2. En S3, subir un JSON nuevo para procesar (ejemplo `1.1.json`):
   ```json
   {"user":"1", "name":"NFT-Test", "symbol":"TST", "image":"https://mi-url.com/img.png"}
   ```
3. Esperar a que el script detecte el archivo, ejecute Rust y suba `solana.1.1.json`.

## 🔍 Pruebas manuales de componentes

- Ejecutar Rust manual:
  ```powershell
  cd src
  cargo run -- 1 1 "TestNFT" "TST" "https://itbsblock.s3.amazonaws.com/1.1.json" "https://mi-url.com/img.png"
  ```

- Ejecutar JS `send.js`:
  ```powershell
  node src/Sendtosolana/send.js "<SAAS_PRIVATE_BASE58>" "Test" "TST" "https://itbsblock.s3.amazonaws.com/1.1.json"
  ```

- Ejecutar JS `transfer.js`:
  ```powershell
  node src/Sendtosolana/transfer.js "<SAAS_PRIVATE_BASE58>" "<MINT_PUBKEY>" "<USER_PUBKEY>"
  ```

## 🗂️ Archivos de control importantes
- `user_controler.json` -- registro local de número de archivos por usuario.
- `src/wallets.json` -- wallets SAAS y usuarios con balances y mint list.
- `amazon.py` -- monitor, ejecución y subida S3 de resultados.
- `src/main.rs` -- proceso core de wallet y llamada JS.
- `src/Sendtosolana/*` -- interacción blockchain Metaplex/SPL.

## 📝 Mantenimiento y mejoras sugeridas
- Manejo más robusto de errores para JSON faltantes y fallos AWS/Solana.
- Añadir logs (info/warn/error), no solo `print`.
- Crear tests unitarios para `src/modulos/*` y para `amazon.py`.
- Parametrizar bucket S3 y cluster (devnet/mainnet) desde config.
- Asegurar cifrado de claves privadas y no guardarlas en texto plano en producción.

## 📌 Nota
El código actual está en modo `devnet`. Para mainnet se deben actualizar los endpoints Solana y tener una wallet con SOL real.
