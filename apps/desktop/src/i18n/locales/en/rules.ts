export const rules = {
  "rule.SL-0001": "New executable from a user-writable path",
  "rule.SL-0002": "New persistence from a user-writable path",
  "rule.SL-0003": "Startup change after new executable",
  "rule.SL-0004": "Unusual scripting command line",
  "rule.SL-0005": "Repeated external connection",
  "rule.SL-0006": "New executable in startup or service path",
  "rule.SL-0007": "Sensitive-account service from an unusual path",
  "rule.SL-0008": "Security control service changed",
  "rule.SL-0009": "Repeated failed logons",
  "rule.SL-0010": "Security log cleared or audit policy changed",
  "rule.SL-0011": "New or unusual driver",
  "rule.SL-0012": "Correlated process to persistence to network chain",
} as const;
