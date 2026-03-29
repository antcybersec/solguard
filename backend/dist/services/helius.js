"use strict";
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
exports.HeliusService = void 0;
// src/services/helius.ts
const helius_sdk_1 = require("helius-sdk");
const dotenv_1 = __importDefault(require("dotenv"));
dotenv_1.default.config();
const heliusApiKey = process.env.HELIUS_API_KEY;
class HeliusService {
    constructor() {
        this.helius = heliusApiKey ? new helius_sdk_1.Helius(heliusApiKey) : null;
    }
    async getTransactionsForAddress(address) {
        if (!this.helius) {
            console.warn('Helius API key is missing. Returning mocked transaction data.');
            return this.getMockedTransactions(address);
        }
        try {
            // Fetch transaction history
            // @ts-ignore: getEnrichedTransactions might be missing in these specific typings
            const response = await this.helius.rpc.getEnrichedTransactions({
                address
            });
            return response;
        }
        catch (error) {
            console.error('Helius API error:', error);
            throw new Error('Failed to fetch transactions from Helius.');
        }
    }
    getMockedTransactions(address) {
        // Generate an array of fake transactions for testing the AI analysis without valid keys
        return [
            {
                description: `user ${address} swapped 10 SOL for 5000 MEME_TOKEN`,
                type: 'SWAP',
                timestamp: Date.now() / 1000 - 3600,
                tokenTransfers: [
                    { mint: 'So11111111111111111111111111111111111111112', tokenAmount: -10 },
                    { mint: 'mocked_meme_token_xyz', tokenAmount: 5000 }
                ]
            },
            {
                description: `user ${address} swapped 50 USDC for 150 NEW_TOKEN`,
                type: 'SWAP',
                timestamp: Date.now() / 1000 - 86400,
                tokenTransfers: [
                    { mint: 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v', tokenAmount: -50 },
                    { mint: 'mocked_new_token_abc', tokenAmount: 150 }
                ]
            }
        ];
    }
}
exports.HeliusService = HeliusService;
