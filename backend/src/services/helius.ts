// src/services/helius.ts
import { Helius } from 'helius-sdk';
import dotenv from 'dotenv';

dotenv.config();

const heliusApiKey = process.env.HELIUS_API_KEY;

export class HeliusService {
  private helius: Helius | null;

  constructor() {
    this.helius = heliusApiKey ? new Helius(heliusApiKey) : null;
  }

  async getTransactionsForAddress(address: string) {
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
    } catch (error) {
      console.error('Helius API error:', error);
      throw new Error('Failed to fetch transactions from Helius.');
    }
  }

  private getMockedTransactions(address: string) {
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
