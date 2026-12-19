Evaluate each case with the supplied snapshot and context. Compare the value,
zero-based variation, reason and any rule ID, position, error or bucket.
Missing bucket means fixed placement. Wrong type and not ready are client
errors tested in the SDK because an untyped loaded ruleset cannot return them.

Independent reference for bucket.json (Python mmh3 5.2.0):

    mmh3.hash(f"{flagKey}.{salt}.{value}", signed=False) % 100000

Use zero directly for missing, fractional and nonscalar inputs and booleans.
