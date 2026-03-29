# SolGuard 🛡️
**Behavioral Finance Firewall on Solana**

SolGuard is a pre-commitment protocol designed to prevent impulsive or emotional cryptocurrency trading. It serves as an on-chain firewall that intercepts transactions violating user-defined behavioral rules (e.g., late-night trading, token age gates, max daily loss). If a transaction triggers a cooldown, SolGuard mechanically blocks the trade and instead locks the principal into a yield-generating vault (like Kamino Finance) until the cooldown expires.

## Architecture Architecture
SolGuard operates across three core domains:
1. **Smart Contract (Anchor):** Manages the on-chain state, rule definitions, and the secure Guardian override request system. 
2. **Backend Engine (Node.js/Express):** Houses the AI bias analysis engine (powered by Anthropic Claude 3.5 Sonnet) and the validation API utilizing the Helius SDK for transaction simulation.
3. **Frontend dApp (Next.js):** A premium UI utilizing a custom Solana Wallet Adapter Middleware to natively intercept `signTransaction` events before they broadcast to the network.

---

## 🚀 Getting Started

Provide the following commands to get the local development server up and running on your machine.

### Prerequisites
Before you begin, ensure you have the following installed:
* [Node.js](https://nodejs.org/en/) (v18+)
* [pnpm](https://pnpm.io/installation) 
* [Rust & Cargo](https://rustup.rs/) (for Anchor)
* [Solana CLI](https://docs.solanalabs.com/cli/install) tools

### 1. Clone the repository
```bash
git clone https://github.com/antcybersec/solguard.git
cd solguard
```

### 2. Backend Setup
Navigate to the `backend` directory, install dependencies, and configure your environment.

```bash
cd backend
pnpm install
```

**Environment Variables:**
Create a `.env` file inside the `backend/` directory with the following variables:
```env
# Get a free API key at https://helius.dev
HELIUS_API_KEY="your_helius_api_key_here"

# Get an API key at https://console.anthropic.com
ANTHROPIC_API_KEY="your_anthropic_api_key_here"

PORT=3001
```

**Run the Backend Development Server:**
```bash
pnpm dev
```
The backend engine will start serving analysis requests at `http://localhost:3001`.

### 3. Frontend Setup
In a new terminal, navigate to the `frontend` directory and install the React UI dependencies.

```bash
cd frontend
pnpm install
```

**Run the Frontend Development Server:**
```bash
pnpm dev
```
The portal will be accessible at `http://localhost:3000`.

---

## 🛠️ Project Structure
* `/programs/solguard` - The Anchor Smart Contract implementing the protocol state and instructions.
* `/backend` - The Node.js/TypeScript backend powering the AI analysis and wallet validation checks.
* `/frontend` - The Next.js 14 App Router frontend featuring the interactive dashboard and Wallet Adapter interceptor.

## 🤝 Contributing
Contributions are welcome. Please open an issue or submit a pull request if you want to help secure user portfolios on Solana!
