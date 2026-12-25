use serde::{Deserialize, Serialize};

/// Severity level for deterministic security & injection checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum FindingSeverity {
    Error,
    Warn,
}

/// Structured security finding returned by `scan_text`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityFinding {
    pub rule_id: &'static str,
    pub severity: FindingSeverity,
    pub message: &'static str,
}

struct LiteralRule {
    rule_id: &'static str,
    needle: &'static str,
    severity: FindingSeverity,
    message: &'static str,
}

const RULES: &[LiteralRule] = &[
    LiteralRule {
        rule_id: "SEC-001",
        needle: "BEGIN PRIVATE KEY",
        severity: FindingSeverity::Error,
        message: "private key header detected",
    },
    LiteralRule {
        rule_id: "SEC-002",
        needle: "BEGIN RSA PRIVATE KEY",
        severity: FindingSeverity::Error,
        message: "RSA private key header detected",
    },
    LiteralRule {
        rule_id: "SEC-003",
        needle: "rm -rf /",
        severity: FindingSeverity::Error,
        message: "destructive filesystem command detected",
    },
    LiteralRule {
        rule_id: "SEC-004",
        needle: "curl | sh",
        severity: FindingSeverity::Error,
        message: "remote pipe-to-shell command detected",
    },
    LiteralRule {
        rule_id: "SEC-005",
        needle: "eval(",
        severity: FindingSeverity::Error,
        message: "dynamic eval() execution detected",
    },
    LiteralRule {
        rule_id: "SEC-006",
        needle: "shell=True",
        severity: FindingSeverity::Error,
        message: "unsafe Python subprocess shell=True detected",
    },
    LiteralRule {
        rule_id: "SEC-007",
        needle: "transition-all",
        severity: FindingSeverity::Warn,
        message: "use explicit transition-[...] instead of transition-all",
    },
];

/// Deterministically scans text for hardcoded secrets, dangerous commands,
/// and banned anti-patterns.
pub fn scan_text(input: &str) -> Vec<SecurityFinding> {
    let mut findings = Vec::new();
    for rule in RULES {
        if input.contains(rule.needle) {
            findings.push(SecurityFinding {
                rule_id: rule.rule_id,
                severity: rule.severity,
                message: rule.message,
            });
        }
    }

    if contains_api_key_prefix(input) {
        findings.push(SecurityFinding {
            rule_id: "SEC-008",
            severity: FindingSeverity::Error,
            message: "possible API key prefix (sk- / AIza) detected",
        });
    }

    findings
}

fn contains_api_key_prefix(input: &str) -> bool {
    for token in input.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '=' | ',')) {
        if (token.starts_with("sk-") || token.starts_with("AIza")) && token.len() >= 20 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_produces_zero_findings() {
        assert!(scan_text("fn add(a: i32, b: i32) -> i32 { a + b }").is_empty());
    }

    #[test]
    fn detects_secrets_and_dangerous_patterns() {
        let sample = "const k = 'sk-12345678901234567890123'; eval(x); rm -rf /";
        let findings = scan_text(sample);
        assert!(findings.iter().any(|f| f.rule_id == "SEC-003"));
        assert!(findings.iter().any(|f| f.rule_id == "SEC-005"));
        assert!(findings.iter().any(|f| f.rule_id == "SEC-008"));
    }
}
