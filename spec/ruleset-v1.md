# Hegel flags v1

## 1. Document constraints

The [schema](ruleset-v1.schema.json) defines required fields and bounds.
Flag keys use lowercase ASCII words separated by single dots, hyphens or
underscores, start with a letter and have at most 64 bytes. Environment keys
start with a lowercase letter followed by up to 31 lowercase letters, digits
or hyphens. Salts use lowercase Crockford base32. Variation indices start at
zero. Boolean variations are always [true, false]. Values are distinct.
Rollout entries are unique by variation and may have zero weight.
Invalid flags fail independently. Reject unreadable JSON, incompatible format
or missing environment or version. Ignore unknown optional fields.

## 2. MurmurHash3 x86-32

All operations wrap at 32 bits. Start h at 0. For each little-endian four-byte
word k, mix(k) = rotl(k * 0xcc9e2d51, 15) * 0x1b873593.
Set h = rotl(h XOR mix(k), 13) * 5 + 0xe6546b64.
Zero-pad the final partial word on the right and XOR its mix into h.
XOR the original byte count into h. Then apply in order:

    h ^= h >> 16
    h *= 0x85ebca6b
    h ^= h >> 13
    h *= 0xc2b2ae35
    h ^= h >> 16

Shifts are logical. See [conformance cases](vectors/README.md).

## 3. Values and the evaluation context (`hegel-flags-eval`)

### 3.1 Values

`Value` is the JSON data model: `Null`, `Bool(bool)`, `Number(f64)`,
`String(String)`, `Array(Vec<Value>)`, `Object(BTreeMap<String, Value>)`.
Numbers are finite doubles; constructors refuse NaN and infinities. `Value`
is the crate's own type, so the public API does not depend on `serde_json`. Under `json`, `From<serde_json::Value>` and back are provided.

`FlagKind` is `Boolean | String | Number | Json`. `ValueKind` is the kind of
one value. `FlagKind::accepts(&Value)`: boolean accepts `Bool`, string
`String`, number `Number`, JSON accepts any value.

### 3.2 Context

```rust
pub struct Context { key: ContextKey, attributes: BTreeMap<AttributeName, Value> }
Context::new(key) -> Result<Context, InvalidContext>   // key: 1–256 chars, not blank
context.with(name, value) -> Context                   // builder style
context.attribute(&AttributeName) -> Option<&Value>    // "key" returns the key as a String value
```

- `AttributeName`: `^[A-Za-z_][A-Za-z0-9_.-]{0,63}$`. The name `key` is
  reserved and always returns the context key. Attribute values may be any
  `Value`; arrays mean "any of" for clause matching (§ 4.5).
- Use one context per evaluation. Choose a stable key for the rollout unit, such as a customer or organization ID.
- An SDK never sends a context anywhere. Contexts stay in the process.

## 4. Evaluation (`hegel-flags-eval`)

### 4.1 Flag configuration

```rust
pub struct FlagConfig {
    key: FlagKey, kind: FlagKind, variations: Variations, salt: Salt,
    version: u64,            // the flag's version, for logs
    state: FlagState,        // On | Off
    off_variation: VariationIndex,
    rules: Vec<Rule>,
    default: Serve,
}
```

`FlagConfig::new(…) -> Result<FlagConfig, InvalidFlag>` checks every
variation index is in range, rollout weights add up to 100 000, variations
match the kind, and rule IDs are unique. An invalid flag cannot be built,
so `evaluate` cannot fail on structure. A decoded flag that fails these
checks becomes an **unusable flag** that evaluates to the error
`malformed_flag` (§ 4.6), so one bad flag never spoils the ruleset.

### 4.2 Algorithm

```
flag.evaluate(ctx):
  if flag.state is Off           → serve off_variation,             reason Off
  for (index, rule) in rules:
      if rule.matches(ctx)       → serve rule.serve.resolve(ctx),   reason RuleMatch { index, id }
  serve default.resolve(ctx),                                         reason Default

rule.matches(ctx)   = every clause matches (a rule has at least one clause)
serve.resolve(ctx)  = Variation(i) → i
                    | Rollout(r)   → r.variation_for(r.bucket(ctx, flag.key, flag.salt))
```

Every serve result also says whether it came from a rollout
(`Reason::RuleMatch { index, id, rollout: Placement }` where `Placement` is
`Fixed` or `InRollout { bucket }`), so the console and logs can show it.

### 4.3 Evaluation result

```rust
pub struct Evaluation { pub value: Value, pub variation: Option<VariationIndex>, pub reason: Reason }
pub enum Reason {
    Off,
    RuleMatch { index: usize, id: RuleId, placement: Placement },
    Default { placement: Placement },
    Error(ErrorKind),
}
```

`Ruleset::evaluate(&FlagKey, &Context) -> Evaluation` returns
`Error(FlagNotFound)` with `variation: None` and `value: Null` when the flag
is absent. Typed accessors in the SDK turn that into the caller's default.

### 4.4 Bucketing

```
input  = utf8(flag_key) + "." + utf8(salt) + "." + utf8(bucket_value)
hash   = murmur3_x86_32(input, seed = 0)          (unsigned 32-bit)
bucket = hash mod 100_000                          (0 ..= 99_999)
```

- `bucket_value` is the bucket-by attribute: the context key by default. A
  string is used as is; an integer-valued number as its decimal digits
  (`42`, not `42.0`); any other type, or a missing attribute, means the
  context **cannot be bucketed** and gets bucket 0 (it lands in the first
  weighted variation). The vectors pin these cases.
- `rollout.variation_for(bucket)` walks the weights in order, adding each
  weight, and returns the first variation whose running sum is greater than
  the bucket. Weights add up to 100 000, so every bucket lands.
- The salt is 16 random lowercase base32 characters chosen when the flag is
  created. It never changes, so a context stays in its bucket while the
  percentage grows (raising 10 % to 20 % keeps the first 10 % in). Restoring
  an archived flag keeps the salt.
- Why murmur3: it is short to write in any language (about 30 lines, no
  library), fast, and distributes well; SHA-based hashing would make the eval
  crate depend on a hash crate or hand-written SHA. It is not used for
  security.
- The engine's tests check that 100 000 random keys at a 25 % rollout land
  within 24.5–25.5 %.

### 4.5 Operators

| Operator | Context value | Clause values | Matches when |
| --- | --- | --- | --- |
| `in` | string, number or bool | same kind | the value equals any clause value |
| `not_in` | string, number or bool | same kind | the value equals none of them |
| `starts_with` | string | strings | it starts with any |
| `ends_with` | string | strings | it ends with any |
| `contains` | string | strings | it contains any as a substring |
| `lt`, `lte`, `gt`, `gte` | number | numbers | it compares so with any |

- Strings compare exactly, by Unicode scalar values, case-sensitively.
  Numbers compare as doubles; `1` equals `1.0`.
- **Arrays.** If the context value is an array, the clause matches when any
  element matches (for `not_in`: when no element is in the values).
- **Missing or wrong type** never matches, for every operator.
- Unknown operator in a decoded ruleset: the flag becomes unusable with error
  `unsupported`. Later formats may add `matches` (regex),
  `semver_*`, `before`/`after` and `segment`.

### 4.6 Error kinds

`flag_not_found`, `wrong_type` (the caller asked for a bool from a string
flag), `not_ready` (the SDK has no ruleset yet), `malformed_flag` (fails
§ 4.1 checks), `unsupported` (an operator or serve the evaluator does not
know). Each SDK returns the caller's default value with the error reason.

## 5. Ruleset format `hegel.flags/v1`

### 5.1 Document

```json
{
  "format": "hegel.flags/v1",
  "environment": "production",
  "version": 1734265200123,
  "flags": {
    "checkout": {
      "kind": "boolean",
      "version": 7,
      "salt": "k3j9q2m8x7c4v1b6",
      "variations": [true, false],
      "on": true,
      "offVariation": 1,
      "rules": [
        {
          "id": "r8x2kq4m",
          "clauses": [{ "attribute": "org", "op": "in", "values": ["acme"] }],
          "serve": { "variation": 0 }
        }
      ],
      "default": {
        "rollout": {
          "bucketBy": "key",
          "weights": [{ "variation": 0, "weight": 25000 }, { "variation": 1, "weight": 75000 }]
        }
      }
    }
  }
}
```

- `version` is the **ruleset version**: the commit time in milliseconds of
  the change that built it, made strictly increasing per environment.
  SDKs only use it for logs and to refuse an older ruleset after a newer one.
- The ETag is `"v1-<version>"` (quoted, strong).
- Variation names and descriptions, flag names, tags and rule descriptions
  are **not** in the ruleset. SDKs do not need them, and keeping them out
  keeps rulesets small and less revealing.
- Keys inside `flags` are sorted; the encoder writes no insignificant
  whitespace. A ruleset is at most **256 KB** encoded.

### 5.4 Versioning rules

- **Minor (still v1):** new optional fields, new operators, new serve kinds.
  An older SDK ignores unknown fields and reports `unsupported` for flags it
  cannot evaluate.
- **Major (v2):** anything that changes the result an existing v1 vector
  expects, removes a field, or changes bucketing. The server would then serve
  v1 and v2 side by side, chosen by `Accept: application/vnd.hegel.flags.v2+json`.
- The eval crate's semver follows its behaviour: a change to any vector is a
  breaking change.
