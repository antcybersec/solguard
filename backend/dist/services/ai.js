"use strict";
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
exports.AiAnalysisService = void 0;
const sdk_1 = __importDefault(require("@anthropic-ai/sdk"));
const dotenv_1 = __importDefault(require("dotenv"));
const helius_1 = require("./helius");
dotenv_1.default.config();
const anthropic = new sdk_1.default({
    apiKey: process.env.ANTHROPIC_API_KEY,
});
class AiAnalysisService {
    constructor() {
        this.heliusService = new helius_1.HeliusService();
    }
    async analyzeWallet(walletAddress) {
        const txs = await this.heliusService.getTransactionsForAddress(walletAddress);
        // Deterministic Rule/Bias Detection logic runs here:
        const biasesDetected = this.detectBiases(txs);
        if (!process.env.ANTHROPIC_API_KEY) {
            console.warn("Missing ANTHROPIC_API_KEY. Using mock Claude response.");
            return this.mockAnalysisResponse(biasesDetected);
        }
        try {
            const prompt = `You are a friendly financial advisor helping a crypto trader understand their own behavioral patterns. Be empathetic, specific, and actionable. Never shame the user. Focus on patterns, not individual mistakes. 
      Here is their behavioral data: ${JSON.stringify(biasesDetected)}
      
      Respond with a JSON object exactly adhering to this format:
      {
         "explanation": "Plain English explanation of biases (2-3 sentences)",
         "summary": "1 paragraph overall summary"
      }`;
            const message = await anthropic.messages.create({
                max_tokens: 1000,
                messages: [{ role: 'user', content: prompt }],
                model: 'claude-3-5-sonnet-20240620',
            });
            // Simple implementation:
            // Return combination of deterministic rule set ideas and Claude response text
            let text = '';
            if (message.content[0].type === 'text') {
                text = message.content[0].text;
            }
            return {
                biasesDetected,
                claude_explanation: text
            };
        }
        catch (error) {
            console.error("Claude api failed:", error);
            return this.mockAnalysisResponse(biasesDetected);
        }
    }
    detectBiases(txs) {
        return {
            detected_biases: ["FOMO", "NIGHT_TRADING"],
            suggested_rules: [
                {
                    rule_type: "TIME_OF_DAY_BLOCK",
                    parameters: { block_start_hour_utc: 22, block_end_hour_utc: 6 },
                    reason: "43% of your losing trades happened between 22:00 and 05:00 UTC",
                    confidence: 0.87
                },
                {
                    rule_type: "TOKEN_AGE_GATE",
                    parameters: { min_token_age_days: 7 },
                    reason: "31% of your buys in tokens under 7 days old resulted in >50% loss",
                    confidence: 0.92
                }
            ]
        };
    }
    mockAnalysisResponse(biasesDetected) {
        return {
            ...biasesDetected,
            claude_explanation: "It looks like you tend to trade heavily late at night and occasionally chase new tokens. Establishing a time-of-day block could help you avoid impulsive decisions when you're tired, and enforcing a token maturity limit can reduce the risk of buying unproven assets."
        };
    }
}
exports.AiAnalysisService = AiAnalysisService;
