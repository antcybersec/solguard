"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
const express_1 = require("express");
const ai_1 = require("../services/ai");
const validation_1 = require("../services/validation");
const router = (0, express_1.Router)();
const aiService = new ai_1.AiAnalysisService();
const validationService = new validation_1.ValidationService();
router.post('/analyze-wallet', async (req, res) => {
    try {
        const { wallet_address } = req.body;
        if (!wallet_address)
            return res.status(400).json({ error: 'Missing wallet_address' });
        const analysis = await aiService.analyzeWallet(wallet_address);
        res.json(analysis);
    }
    catch (error) {
        res.status(500).json({ error: 'Failed to analyze wallet' });
    }
});
router.post('/validate-transaction', async (req, res) => {
    try {
        const { wallet_address, transaction_base64, rules } = req.body;
        if (!wallet_address || !transaction_base64)
            return res.status(400).json({ error: 'Missing parameters' });
        const result = await validationService.validateTransaction(wallet_address, transaction_base64, rules || []);
        res.json(result);
    }
    catch (error) {
        res.status(500).json({ error: 'Validation failed' });
    }
});
router.get('/user/:wallet/profile', (req, res) => {
    res.json({ profile: {}, rule_set: {}, state: {}, vault_balance: {} });
});
router.get('/user/:wallet/override-requests', (req, res) => {
    res.json({ requests: [] });
});
router.post('/guardian/notify', (req, res) => {
    res.json({ success: true });
});
exports.default = router;
