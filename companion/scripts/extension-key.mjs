// Public key only: RSA-2048 SubjectPublicKeyInfo DER, base64. It is copied into
// the manifest `key` field, which pins the extension ID across Chrome, Edge and
// Brave for unpacked builds. The matching private key is NOT stored in this
// repository (the private key was discarded after generating the public key).
export const EXTENSION_PUBLIC_KEY =
  'MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAvzNCeR8RO32fjq3pgig9o+2zqk4UBu1vKzWPKJWpFeJ773mFOcAvNXCGRzXoN15YMtlXBBmaPK/3jrayEHnkzm/3f/kyB/+1qJABkvf2p9PoZzEEmw1lZYllKviEc1OxXqoW1JOPVWRjjUgYyh8wgGRA+ImJTuLYdbut3LuEQum8uBur2HaxKcU4RJ0mvxZGq9S+xNNpH/Hc6vrx8No4fMVP+RRHk/R1A+LLolToWYR7zEjH/QW1zsARcvzdnTHTm0MWJxtEalk+1h6jwkHxXZ0cFYIKSAKiEnwq6ZFDe6VXClc2OzKH4046MWmPoV3yEQY0qtRBokeiCs79ZZ/12QIDAQAB';
