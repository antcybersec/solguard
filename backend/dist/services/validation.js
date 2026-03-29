"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.ValidationService = void 0;
class ValidationService {
    constructor() { }
    async validateTransaction(walletAddress, txBase64, rules) {
        // In a real scenario, this would deserialize the txBase64 into a VersionedTransaction
        // and analyze the instructions against the ruleset.
        let allowed = true;
        let violations = [];
        // Evaluate against provided ruleset
        for (const rule of rules) {
            if (!rule.active)
                continue;
            if (rule.rule_type === 'TIME_OF_DAY_BLOCK') {
                const currentHour = new Date().getUTCHours();
                const start = rule.parameters.block_start_hour_utc;
                const end = rule.parameters.block_end_hour_utc;
                const isBlocked = start <= end
                    ? currentHour >= start && currentHour < end
                    : currentHour >= start || currentHour < end;
                if (isBlocked) {
                    allowed = false;
                    violations.push({
                        rule_type: 'TIME_OF_DAY_BLOCK',
                        error_code: 6002,
                        message: 'Trading is blocked during this time window per your rules.',
                    });
                }
            }
            // Other rule enforcements go here...
        }
        return { allowed, violations };
    }
}
exports.ValidationService = ValidationService;
