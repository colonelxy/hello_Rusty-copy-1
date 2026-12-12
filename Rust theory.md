# Rust for Solana Auditors — for Total Beginners

## Table of Contents

- [Rust for Solana Auditors — for Total Beginners](#rust-for-solana-auditors--for-total-beginners)
  - [Table of Contents](#table-of-contents)
  - [Week 1 — Reading Your First Lines of Rust](#week-1--reading-your-first-lines-of-rust)
  - [Week 2 — Functions and Control Flow](#week-2--functions-and-control-flow)
    - [Lesson 8 — Functions: writing your own](#lesson-8--functions-writing-your-own)
    - [Lesson 9 — Control flow: if, else, and match](#lesson-9--control-flow-if-else-and-match)
    - [Lesson 10 — Loops: for, while, and loop](#lesson-10--loops-for-while-and-loop)
    - [Lesson 11 — Structs: bundling related data](#lesson-11--structs-bundling-related-data)
    - [Lesson 12 — Methods: giving structs behavior with impl](#lesson-12--methods-giving-structs-behavior-with-impl)
    - [Lesson 13 — Review: read a struct + impl cold](#lesson-13--review-read-a-struct--impl-cold)
  - [Week 3 — Ownership: Rust's Superpower and Your New Nightmare](#week-3--ownership-rusts-superpower-and-your-new-nightmare)
    - [Lesson 14 — Memory, briefly: the stack, the heap, and why it matters](#lesson-14--memory-briefly-the-stack-the-heap-and-why-it-matters)
    - [Lesson 15 — Ownership: the one rule that changes everything](#lesson-15--ownership-the-one-rule-that-changes-everything)
    - [Lesson 16 — Borrowing: how to use a value without taking it](#lesson-16--borrowing-how-to-use-a-value-without-taking-it)
    - [Lesson 17 — Mutable borrowing: \&mut and the exclusive reference](#lesson-17--mutable-borrowing-mut-and-the-exclusive-reference)
    - [Lesson 18 — clone, Copy, and when to use which](#lesson-18--clone-copy-and-when-to-use-which)
  - [Week 4 — Data Modeling and Failure](#week-4--data-modeling-and-failure)
    - [Lesson 19 — Option and Result: making failure visible](#lesson-19--option-and-result-making-failure-visible)
    - [Lesson 20 — Pattern matching: match, if let, and let-else](#lesson-20--pattern-matching-match-if-let-and-let-else)
    - [Lesson 21 — Custom error types](#lesson-21--custom-error-types)
    - [Lesson 22 — Collections: Vec and HashMap](#lesson-22--collections-vec-and-hashmap)
  - [Week 5 — Solana, From Zero](#week-5--solana-from-zero)
    - [Lesson 23 — What Solana actually is (and what it isn't)](#lesson-23--what-solana-actually-is-and-what-it-isnt)
    - [Lesson 24 — Accounts: the file system of Solana](#lesson-24--accounts-the-file-system-of-solana)
    - [Lesson 25 — Program Derived Addresses (PDAs): how programs own accounts](#lesson-25--program-derived-addresses-pdas-how-programs-own-accounts)
    - [Lesson 26 — Reading an Anchor program, line by line](#lesson-26--reading-an-anchor-program-line-by-line)
    - [Lesson 27 — Reading raw Solana (no Anchor)](#lesson-27--reading-raw-solana-no-anchor)
    - [Lesson 28 — CPIs: calling one program from another](#lesson-28--cpis-calling-one-program-from-another)
    - [Lesson 29 — The auditor's checklist, distilled](#lesson-29--the-auditors-checklist-distilled)
    - [Lesson 30 — Capstone: audit a small program end-to-end](#lesson-30--capstone-audit-a-small-program-end-to-end)

## Week 1 — Reading Your First Lines of Rust


```




### Lesson 6 — The as cast: how numbers silently change



### Lesson 7 — Review: cold-read a tiny program
You'll learn: How to read unfamiliar code as an auditor.

Here is a small program you've never seen. Do not run it yet. Read it carefully. There are three bugs in 20 lines. Can you find them?

```rust
struct Pool {
    reserve: u64,
    shares: u64,
}

impl Pool {
    fn deposit(&mut self, amount: u64) -> u64 {
        let shares = amount * self.shares / self.reserve;
        self.reserve += amount;
        self.shares += shares;
        shares
    }

    fn withdraw(&mut self, shares: u64) -> u64 {
        let amount = shares * self.reserve / self.shares;
        self.shares -= shares;
        self.reserve -= amount;
        amount
    }
}

fn main() {
    let mut p = Pool { reserve: 0, shares: 0 };
    p.deposit(100);
}
```

Do not read the answer below yet. Spend 5 minutes on it.

Answer:

Bug 1: Division by zero on the first deposit. When p starts as { reserve: 0, shares: 0 } and you call p.deposit(100), the line amount * self.shares / self.reserve computes 100 * 0 / 0. The divisor self.reserve is 0, so this panics. The very first deposit breaks the contract.

Bug 2: Unchecked multiplication. amount * self.shares uses *, which wraps in release mode. If amount is close to u64::MAX, the result wraps to near zero, and the depositor's shares are computed wrong. Same for shares * self.reserve in withdraw.

Bug 3: Subtraction underflow. In withdraw, if amount computed somehow exceeds self.reserve (which it shouldn't in exact math, but floating-point-free math can still underflow), self.reserve -= amount wraps to a huge number in release mode.

Bonus observation: The deposit function returns shares, but withdraw requires shares as input — so the API is asymmetric. That's a design question, not a bug per se, but a good audit flags it.

If you found at least 2 of 3, you're already reading with the right instinct. If you found all 3, you already think like an auditor.

If you found none, that's expected too — this is only Lesson 7. Don't be discouraged. The point of this exercise is to show you what the rest of the course is training your eye to catch.

What just happened
Notice that you didn't need to know what a "pool" or "shares" meant to find these bugs. You looked at arithmetic and saw +, *, /, - without any checked_ wrappers. That's the auditor's pattern: know the failure classes, then scan for them.

Try it
Now run the code. cargo run will show you the division-by-zero panic in debug. Then change { reserve: 0, shares: 0 } to { reserve: 1000, shares: 1000 } and run cargo run --release with p.deposit(u64::MAX). Watch what happens to the numbers. That's a real overflow in a real (well, miniature) protocol.

Beginner trap
It's tempting to think "well, real protocols would never start at zero." They do. Empty pools exist. New vaults exist. The reserve == 0 case must always be handled — check for if self.reserve == 0 { … } or use checked_div and handle None.

Auditor's eye
The three bugs in this exercise — division by zero, unchecked multiplication, subtraction underflow — are the top three DeFi findings, in roughly that order of frequency. You will find them hundreds of times. They look simple. They are simple. And they steal real money every week.

## Week 2 — Functions and Control Flow
### Lesson 8 — Functions: writing your own
You'll learn: How to define and call functions, and what a "return value" is.

You've already seen fn main(). Now let's write our own functions.

```rust
fn add(a: u64, b: u64) -> u64 {
    a + b
}

fn main() {
    let result = add(3, 5);
    println!("{}", result);
}
Output: 8
```

Break it down:

fn add(a: u64, b: u64) -> u64 — declares a function named add.

(a: u64, b: u64) — two parameters: a of type u64, b of type u64. Parameters are inputs the function receives.

-> u64 — the return type. This function returns a value of type u64.

{ a + b } — the body. Notice: no ; after a + b, and no return keyword. The last expression in a function body is automatically the return value.

let result = add(3, 5); — calls the function with arguments 3 and 5, and stores the returned value in result.

Two ways to return
The two forms below are identical in behavior:

```rust
fn double(x: u64) -> u64 {
    x * 2               // tail expression — no semicolon
}

fn double_again(x: u64) -> u64 {
    return x * 2;       // explicit return — with semicolon
}
```

Beginners find the first confusing. It becomes natural in a week. The rule: no semicolon at the end of the last expression = return it. Semicolon = run it and throw away the result.

The critical difference: expression vs. statement

```rust
fn main() {
    let x = 5;      // statement: ends in ;
    let y = 10;     // statement
    // let z = 15    // ERROR: missing semicolon at end of statement
}
```

If the last line of a function is a statement (ends in ;), the function returns (), the "unit" type — an empty value. If you declared -> u64 but returned (), the compiler errors.

Functions that return nothing

```rust
fn greet(name: &str) {
    println!("hello, {}", name);
}

fn main() {
    greet("Alice");
}
```

The -> ... is omitted, which means the return type is (). That's Rust's "nothing" type.

&str in function parameters
fn greet(name: &str) takes a string slice, which is a view into text. "Alice" is a &str literal. We'll cover &str vs String in Week 3.

Functions that take no arguments

```rust
fn answer() -> u64 {
    42
}

fn main() {
    println!("{}", answer());
}
```

Empty parentheses = no inputs.

What just happened
fn name(params) -> ReturnType { body } defines a function.

The last expression without a ; is the return value. Or use return value;.

A function with no -> returns () (nothing).

Try it
Write three functions:

fn square(x: u64) -> u64 returning x * x

fn is_even(x: u64) -> bool returning x % 2 == 0

fn greet(name: &str) that prints "hello, {name}"

Call all three from main.

Beginner trap
Two beginner errors:

Forgetting the -> for a function that returns something. If you write fn double(x: u64) { x * 2 }, the compiler will warn you that the return value is unused and the function returns (). Read the error carefully.

Adding a semicolon to the last line. fn double(x: u64) -> u64 { x * 2; } returns (), not u64, and errors. No semicolon on tail expressions.

Auditor's eye
Every function is a trust boundary. Its parameters are the inputs an attacker controls; its return value is what the caller trusts. The audit questions are always:

What assumptions does the function make about its parameters?

Are those assumptions checked inside the function, or are they the caller's job?

If a caller passes a hostile value, what does the function do?

The third one is the one most bugs answer wrongly.

### Lesson 9 — Control flow: if, else, and match
You'll learn: How to make decisions in Rust, and why if is an expression.

```rust
fn main() {
    let number = 7;

    if number % 2 == 0 {
        println!("even");
    } else {
        println!("odd");
    }
}
Output: odd
```

if condition { … } — runs the block only if condition is true.

number % 2 == 0 — number % 2 is the remainder of number divided by 2 (0 if even, 1 if odd); == compares to 0. So the condition is true when number is even.

else { … } — runs if the condition was false.

Note: == is comparison. = is assignment. Do not confuse them. (Same rule as Python, opposite of SQL.)

if is an expression
Unlike C, Java, or Python, if in Rust returns a value:

```rust
fn main() {
    let number = 7;
    let parity = if number % 2 == 0 { "even" } else { "odd" };
    println!("{}", parity);
}
```

Both branches return &str, so the if expression has type &str, and parity is a &str. If the two branches had different types, this would be an error.

else if chains

```rust
fn classify(n: u64) -> &'static str {
    if n == 0 {
        "zero"
    } else if n < 10 {
        "small"
    } else if n < 100 {
        "medium"
    } else {
        "large"
    }
}
```

Reads like English. &'static str means "a string slice that lives forever" — don't worry about the 'static for now, it's just what string literals are.

match: the safer if/else chain
When you're matching against a specific set of values, Rust has match:

```rust
fn describe(n: u64) -> &'static str {
    match n {
        0 => "zero",
        1 => "one",
        2 | 3 => "two or three",
        4..=10 => "four through ten",
        _ => "something else",
    }
}
```

match n { … } — compares n against each arm.

0 => "zero" — if n == 0, the value is "zero".

2 | 3 => … — the | means "or." Matches 2 or 3.

4..=10 => … — the ..= is an inclusive range. Matches 4, 5, …, 10.

_ => … — the wildcard. Matches anything not caught above. Crucially, match must be exhaustive — every possible value must have an arm, or the compiler errors.

Why match matters for auditing
match forces exhaustiveness. If you add a new value to an enum (Week 3) and match on it, the compiler reminds you everywhere it's used. This means you cannot forget to handle a new instruction in match-based code.

if/else has no such guarantee. If you add a new instruction type and write if is_deposit { … } else if is_withdraw { … }, the new instruction silently falls through with no handler. That is a real audit finding class.

What just happened
if / else if / else runs the first branch whose condition is true.

if is an expression — it returns a value.

match compares against specific patterns and forces exhaustiveness.

Try it
Write a function fn grade(score: u64) -> &'static str that returns:

"A" for 90–100

"B" for 80–89

"C" for 70–79

"F" otherwise

Use match with ranges (90..=100).

Beginner trap
if x { } in Rust requires x to be a bool. You cannot use a number as a boolean like in C or JavaScript. if 1 { } is an error. This is a feature: it prevents the classic if (x = 5) typo from compiling.

Another trap: else if is two words, not elif or elseif.

Auditor's eye
Wherever there's a match or if/else chain in an instruction dispatcher, ask:

Is there a wildcard arm (_ => …) that silently accepts unknown inputs? An _ => {} that does nothing is a red flag — an unknown instruction gets silently accepted.

Does one arm of the if-chain do nothing at all? Same issue.

Do two arms differ only in a subtle way? Those are often copy-pasted and one has a bug.

### Lesson 10 — Loops: for, while, and loop
You'll learn: How to repeat code, and why an unbounded loop is a DoS.

Rust has three loop keywords:

```rust
fn main() {
    // 1. for — iterate over a range or collection
    for i in 0..5 {
        println!("i = {}", i);
    }

    // 2. while — run while a condition is true
    let mut count = 0;
    while count < 3 {
        println!("count = {}", count);
        count += 1;
    }

    // 3. loop — run forever until you `break`
    let mut n = 0;
    loop {
        n += 1;
        if n == 2 {
            break;
        }
    }
    println!("final n = {}", n);
}
```

Output: i = 0 … i = 4, then count = 0 … count = 2, then final n = 2.

for i in 0..5 — 0..5 is an exclusive range: 0, 1, 2, 3, 4 (not 5). For inclusive, 0..=5 gives 0 through 5.

while count < 3 — checks the condition before each iteration.

loop { … break; } — runs forever until it hits break. break exits the loop. continue skips to the next iteration.

The .iter() pattern
You'll mostly loop over collections:

```rust
fn main() {
    let items = vec![10, 20, 30];
    let mut sum = 0;
    for item in &items {
        sum += item;
    }
    println!("{}", sum);     // 60
}
```

vec![…] — a macro that creates a Vec (a growable list — think "dynamic array"). We'll cover Vec properly in Week 4.

for item in &items — loop over items by reference (borrow). We'll cover & in Week 3. For now: &items means "look at each item without taking ownership."

for item in items (without &) would move each item out of the vector. So if the type isn't Copy, this breaks the vector. Again, Week 3.

Why loops matter for audits
A loop's iteration count must be bounded by the protocol, not by user input.

```rust
// DANGEROUS: `items` comes from the user
fn process(items: Vec<u64>) -> u64 {
    let mut sum = 0;
    for i in &items {
        sum += i;     // also unchecked — double bug
    }
    sum
}
```

On Solana, each iteration costs compute units (CU). There's a fixed budget per transaction. A user who submits a Vec with 100,000 entries can either:

Make the transaction fail after burning their (and maybe the block's) compute budget, or

Consume so much compute that the transaction silently runs out of budget and the state changes done so far are reverted — but the attacker's view of what happened is manipulable.

Either way, an attacker-controlled loop length is a denial-of-service. The safe pattern imposes a maximum: require!(items.len() <= 100, Error::TooManyItems) or similar.

What just happened
for i in a..b iterates over a range; .. is exclusive, ..= is inclusive.

while cond { } iterates while a condition holds.

loop { } iterates forever until break.

Loops over user-controlled collections are a DoS surface.

Try it
Write a function fn sum_evens(limit: u64) -> u64 that returns the sum of all even numbers from 0 to limit (exclusive). Test with limit = 10 (you should get 20).

Then write fn count_down(mut n: u64) that prints n and counts down to 0 using a while loop.

Beginner trap
Infinite loops. while true { } runs forever. for i in 0.. { } (unbounded range) also runs forever. On Solana these will hit the compute-unit limit and abort — but locally they will freeze your terminal. Get in the habit of using bounded ranges.

Also: the loop variable i in for i in 0..5 is a fresh binding each iteration. i += 1 inside the loop does not affect the next iteration (unlike C for loops). If you need explicit control, use while.

Auditor's eye
Search for every loop in a program and answer:

What is the length determined by? If it's user-provided (a Vec from instruction data, an account list), that's a finding.

Is there a maximum enforced? items.len() <= N check somewhere?

Does the loop body do expensive operations? Hashing, CPI calls, or String operations inside a loop are CU bombs even if bounded.

The magic number in a Solana audit is usually ~200,000 compute units for the whole transaction. A single hash costs about 100 CU. A CPI costs thousands. If the loop can run 1,000 times with a CPI per iteration, the attacker wins.

### Lesson 11 — Structs: bundling related data
You'll learn: How to group related values into a single named type.

A struct is a named bundle of related fields. Analogy: a business card has a name, a title, a phone number — three fields that travel together.

```rust
struct Account {
    owner: String,
    balance: u64,
    active: bool,
}

fn main() {
    let alice = Account {
        owner: String::from("Alice"),
        balance: 100,
        active: true,
    };

    println!("{} has {} (active: {})", alice.owner, alice.balance, alice.active);
}
```

struct Account { … } — declares a new struct type named Account with three fields.

owner: String — a field named owner, of type String.

let alice = Account { … }; — creates an instance of Account. The braces here are struct-literal syntax: field name, colon, value, comma.

alice.owner — dot notation to access a field.

Structs in Solana
In Solana, structs are how account state is modeled. An account's data is serialized from a struct like this:

```rust
#[derive(Default)]
pub struct Vault {
    pub authority: [u8; 32],       // a 32-byte public key
    pub total_deposited: u64,
    pub locked: bool,
}
```

The #[derive(Default)] is an attribute (we'll cover attributes and derive in Lesson 13). It auto-generates a Default::default() method that creates a struct with all fields at their zero/empty values.

pub means "public" — accessible from outside the struct's module. [u8; 32] is a fixed-size array of 32 bytes — exactly how a Solana public key is stored.

Structs can contain structs

```rust
struct Point {
    x: i32,
    y: i32,
}

struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

fn main() {
    let r = Rectangle {
        top_left: Point { x: 0, y: 10 },
        bottom_right: Point { x: 10, y: 0 },
    };
    println!("{}", r.top_left.x);       // 0
}
```

What just happened
A struct groups named fields into a new type.

You create an instance with TypeName { field: value, … }.

Access fields with .field.

On Solana, account data is modeled as a struct, serialized in and out.

Try it
Define a struct Book with title: String, author: String, pages: u64, available: bool. Create two instances, one available and one not. Print each.

Beginner trap
Field order doesn't matter when you use field names (like Account { owner: …, balance: … }). But you must use field names in struct literals — you can't write Account("Alice", 100, true). That's a tuple struct (different syntax, covered later).

Every field must be provided when you create a struct unless you use ..Default::default():

```rust
let partial = Account {
    owner: String::from("Alice"),
    ..Default::default()   // fills the rest with defaults
};
```

Auditor's eye
A struct is a security model. Every field has three properties you must determine:

Who can write it? Which instructions modify this field?

What is its invariant? e.g., total_deposited should equal the sum of all depositor balances. Does anything enforce that?

What does reading it assume? If locked is checked in some places but not others, that's a finding.

In Solana, struct fields are the account state. A state machine violation — like setting locked = false without checking authority — is a struct-field-access bug, not a math bug.

### Lesson 12 — Methods: giving structs behavior with impl
You'll learn: How to attach functions to a struct, and what &self / &mut self mean.

A struct alone is just data. impl blocks attach functions to it:

```rust
struct Counter {
    count: u64,
}

impl Counter {
    // Associated function (no self) — creates a new Counter
    fn new() -> Counter {
        Counter { count: 0 }
    }

    // Method (reads self) — returns the current count
    fn get(&self) -> u64 {
        self.count
    }

    // Method (modifies self) — adds to the count
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter::new();
    c.increment();
    c.increment();
    println!("{}", c.get());   // 2
}
```

Break it down:

impl Counter { … } — "implement methods for the Counter type." Everything inside belongs to Counter.

fn new() -> Counter — a constructor-style associated function. No self parameter. You call it as Counter::new() (two colons).

fn get(&self) -> u64 — takes &self, an immutable reference to the instance. It can read fields but not change them. Called as c.get() (dot).

fn increment(&mut self) — takes &mut self, a mutable reference. It can modify fields. Called as c.increment(), and requires c to be declared mut.

The three "self" forms
Form	Meaning	Called as
(no self)	Associated function — doesn't need an instance	Type::name()
&self	Read-only borrow of the instance	instance.name()
&mut self	Read-write borrow — can modify	instance.name() (needs mut instance)
self	Takes ownership of the instance (rare)	instance.name() (instance gone after)
You will see &self and &mut self constantly. self (no &) is used for methods that consume the instance — e.g., .into_iter() on a Vec consumes it.

Why this matters for Solana
Anchor programs attach methods to account structs. A typical handler looks like:

```rust
impl Vault {
    fn deposit(&mut self, amount: u64) -> Result<(), Error> {
        self.total_deposited = self.total_deposited
            .checked_add(amount)
            .ok_or(Error::Overflow)?;
        Ok(())
    }
}
```

The &mut self is the state change. It says "this method will modify the account's stored data." When the method returns, the new state is written back to the account.

If a method takes &self but somehow modifies state via an interior mutable type, that's a bug. It's the signature lying about what the method does.

What just happened
impl Type { … } attaches functions to a type.

fn name(&self) is a read-only method; &mut self is a mutating method; no self is an associated function.

Type::name() calls associated functions; instance.name() calls methods.

Try it
Add a reset method to Counter that sets count = 0. Then add a fn add(&mut self, n: u64) that adds n to count with overflow checking (return Result<(), ()> if it overflows).

Beginner trap
&mut self methods require the variable to be mut. If you write let c = Counter::new(); c.increment(); the compiler errors because c isn't mut. Add let mut c = ….

&self methods can't modify fields. If you write fn bad(&self) { self.count += 1; } you get cannot assign to self.count, as self is a & reference. That's the borrow checker enforcing the signature's promise.

Auditor's eye
&mut self methods are the state-change surface. When auditing, list every &mut self method and ask:

Who is authorized to call this? Is the check in the method, or in the caller?

What state does it modify? Does it update all the fields it should, or does it leave a related field stale?

What does it assume about the current state? Is that assumption checked, or trusted?

&self methods are read-only, so they can't directly corrupt state. But they can return data that the caller trusts — so the question becomes "does the caller validate this return value?"

### Lesson 13 — Review: read a struct + impl cold
You'll learn: Reading a small state model.

```rust
struct Bank {
    total: u64,
    balances: Vec<(u64, u64)>,   // (user_id, balance) pairs
}

impl Bank {
    fn new() -> Self {
        Self { total: 0, balances: Vec::new() }
    }

    fn deposit(&mut self, user: u64, amount: u64) {
        self.total += amount;
        for entry in &mut self.balances {
            if entry.0 == user {
                entry.1 += amount;
                return;
            }
        }
        self.balances.push((user, amount));
    }

    fn withdraw(&mut self, user: u64, amount: u64) -> Result<(), ()> {
        for entry in &mut self.balances {
            if entry.0 == user {
                if entry.1 < amount {
                    return Err(());
                }
                entry.1 -= amount;
                self.total -= amount;
                return Ok(());
            }
        }
        Err(())
    }
}
```

Do not run it. Spend 5 minutes finding four security issues.

Answers:

Bug 1: Unchecked additions. self.total += amount and entry.1 += amount both wrap on overflow. In release mode, a large deposit could reduce total and balances to a wrapped value.

Bug 2: Unchecked subtraction. entry.1 -= amount is guarded by if entry.1 < amount, so this one is actually safe from underflow. But self.total -= amount is unchecked — if total was somehow less than amount (state corruption), this wraps to u64::MAX.

Bug 3: Duplicate entries possible. If two users with the same user id somehow both reach the push — the loop returns on the first match, so normally impossible. But if deposit is called concurrently, or if balances was manipulated outside the function, you can get two entries for the same user. The invariant total == sum of balances is not enforced by construction — it depends on careful, bug-free execution.

Bug 4 (subtle): O(n) iteration. Both functions iterate all balances. In Solana, this is a CU bomb — a bank with 100,000 users would consume all compute on a single lookup. For on-chain, balances would need to be a HashMap or, more likely, individual accounts looked up by PDA. This is a design-level finding, not a bug in the code's correctness.

Bonus observation: Result<(), ()> is a poor error type. It tells the caller that something went wrong, but not what. In audit work, "the caller cannot distinguish failure modes" is itself a finding — it usually means upstream code can't react properly.

What just happened
You just did an audit. You read unfamiliar code, found four issues, and articulated why each is a problem. This is the entire job. The rest of the course is building vocabulary and instinct to do this faster and more reliably.

Beginner trap
It's tempting to think "well the code checks if entry.1 < amount, so it's safe." But the code doesn't check self.total. In a well-designed bank, total == sum(balances) always holds, so the guard on entry.1 would imply the guard on total. But "would imply" relies on an unstated invariant — and invariants without enforcement are bugs waiting to happen. When you see a check on one of two related values, ask "what guarantees the other value?"

Auditor's eye
For any stateful struct, ask:

What's the invariant? (e.g., total == sum of balances)

What enforces it? (nothing in this code — it relies on every operation being correct)

What could break it? (any arithmetic bug, any concurrent modification, any forgotten update)

The most impactful audit findings are invariant breaks — cases where the assumption silently fails.

## Week 3 — Ownership: Rust's Superpower and Your New Nightmare
### Lesson 14 — Memory, briefly: the stack, the heap, and why it matters
You'll learn: The two places Rust stores data, so that ownership makes sense.

This is a theory lesson. No code. Read it slowly.

The stack
When you call a function, Rust allocates a small block of memory called a stack frame. This frame holds the function's local variables and parameters. When the function returns, the frame is destroyed and all local variables in it are gone.

Stack properties:

Fast — allocation and deallocation are just moving a pointer.

Fixed size — the size of each variable must be known at compile time.

LIFO — the last function called is the first to return, so frames pop in order.

Small — typically a few MB. On Solana, only 4 KB per stack frame.

Automatically freed — when the frame goes away, so does its data.

The heap
For data whose size isn't known at compile time (a String whose length depends on user input; a Vec whose length grows at runtime), Rust uses the heap.

Heap properties:

Slower — you ask an allocator for a chunk of memory.

Dynamic size — you can grow or shrink.

No fixed layout — the data can be anywhere in memory; your variable holds a pointer to it.

Not automatically freed — someone has to say "I'm done with this," or it leaks.

Shared with the whole program — large, but limited.

Two variables, two very different things

```rust
let x: u64 = 5;              // stack: 8 bytes, known at compile time
let s: String = String::from("hello");  // stack: 24 bytes (pointer + length + capacity),
                                         // heap: the 5 bytes "hello"
```

x is entirely on the stack. The u64 is 8 bytes. Done.

s is a "smart pointer" on the stack: it holds a pointer to the heap, a length, and a capacity. The actual text "hello" lives on the heap.

So s on the stack and "hello" on the heap are two different things. When s goes out of scope, Rust knows to also free the heap memory s points to. That's the magic of ownership: the stack pointer knows to free the heap data.

Why this is the whole story
Almost every ownership rule exists because of this asymmetry:

Stack data is trivial to copy.

Heap data is expensive to copy and needs to be freed exactly once.

The compiler's job is to guarantee:

Every heap allocation is freed exactly once.

No variable reads heap data after it's freed.

Different languages solve this differently:

C — manual (free), programmer's responsibility to be correct.

Java / Python / Go — garbage collector; a background process frees unused heap data.

Rust — ownership rules enforced by the compiler; zero runtime overhead.

Rust's model is the reason auditors care: there is no "I forgot to free" and no "I used after free" unless you use unsafe. That eliminates entire classes of memory bugs. It introduces a new class of design bugs, which is what you audit.

The critical Solana point
Solana's runtime is harsh about memory:

4 KB stack per frame — a large local array will blow the stack.

Heap is allocated by a bump allocator — very fast but never frees within a transaction.

Compute units are metered — a huge Vec::with_capacity(1_000_000) costs compute even if empty.

This is why Solana programs prefer zero-copy deserialization — read account data directly from the account buffer without copying into a String or Vec. Every copy costs CU and heap. In audit work, to_vec() and clone() in hot paths are red flags for CU exhaustion.

Beginner trap
New Rust programmers coming from garbage-collected languages often think "Rust must have some hidden GC." It doesn't. The compiler works out exactly when to free every value, at compile time, and inserts the free calls. Nothing happens at runtime.

Auditor's eye
Two patterns to look for in Solana code:

Large stack allocations. let buf = [0u8; 10000]; inside a function. That's >4 KB and will abort.

Large heap allocations with attacker-controlled sizes. Vec::with_capacity(user_input) — the attacker controls how much memory you allocate.

Both are CU exhaustion DoS. Neither is a "memory safety" bug — Rust prevents those — but they are bugs.

### Lesson 15 — Ownership: the one rule that changes everything
You'll learn: The single most important concept in Rust, explained three ways.

The rule
Every value has exactly one owner. When the owner goes out of scope, the value is dropped (freed).

"Owner" means the variable that holds the value. "Goes out of scope" means the block ({ … }) it was declared in ends. "Dropped" means the memory is freed and the value is gone.

```rust
fn main() {
    let s = String::from("hello");   // s owns the String
    println!("{}", s);               // print it
}                                    // end of main: s goes out of scope, String is dropped
```

main is a scope (the { } block). s lives until the closing }. Then it's dropped.

The move
Here's the surprising part. When you assign one variable to another, ownership moves:

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;                    // ownership MOVES from s1 to s2

    println!("{}", s2);             // OK: s2 owns the string
    // println!("{}", s1);          // ERROR: s1 no longer owns anything
}
```

Why? Because there is only one String in memory. If both s1 and s2 "owned" it, then when both went out of scope, Rust would try to free it twice — a double-free. So Rust makes s1 invalid after the move.

The compiler error is instructive:

```text
error[E0382]: borrow of moved value: `s1`
  |
4 |     let s2 = s1;
  |              -- value moved here
5 |     println!("{}", s1);
  |                    ^^ value borrowed here after move
```

Read that error. It tells you exactly what happened, where the move was, and where the bad access was. Rust's errors are your friend.

The analogy
Imagine you have a book. When you give it to a friend, you no longer have it. If you both "owned" it, you could both try to return it to the library — a double-free.

Rust models ownership exactly like this: there is one owner at a time. Give it away (move), and you no longer have it.

Passing to functions moves

```rust
fn consume(s: String) {
    println!("{}", s);
}   // s goes out of scope here, String is dropped

fn main() {
    let greeting = String::from("hi");
    consume(greeting);              // greeting is MOVED into consume
    // println!("{}", greeting);    // ERROR: use after move
}
```

Same rule: consume takes ownership of greeting. After the call, main no longer has it.

This is called a "consume" function because it consumes the input.

What happens with copies
For types that are cheap to copy bit-for-bit (like integers), Rust copies instead of moving:

```rust
fn main() {
    let a = 5;
    let b = a;          // COPY, because u64 is Copy
    println!("{} {}", a, b);   // both work
}
```

The distinction is a trait called Copy. All the integer types, bool, char, f64, and simple arrays of them are Copy. String, Vec, and HashMap are not Copy — they own heap data, so they move.

Why this matters for audits
Ownership is automatic and compile-time checked. You will never find an "ownership bug" in Rust because the compiler won't let it build.

But you will find:

clone() calls that hide a move, costing compute and memory.

unsafe blocks where the ownership rules are worked around.

Confusion between "data" and "pointer to data" — an account struct that's cloned and then the clone is mutated, leaving the original stale.

Solana programs are essentially a state machine over owned account structs. Every account is deserialized into a struct owned by the handler. When the handler returns, the struct is written back. A common bug is clone() a struct, mutate the clone, forget to write back. The original account is unchanged. This looks like a state-update bug, but it's rooted in misunderstanding ownership.

What just happened
Every value has exactly one owner.

Moving transfers ownership; the source becomes invalid.

Types with Copy are implicitly copied instead of moved.

Passing to a function, unless the type is Copy or you use a reference, moves ownership in.

Try it

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{}", s1);   // this will error
}
```

Fix it two different ways: (a) make s2 = s1.clone(), or (b) use println!("{}", s2) instead. Understand why each fixes the error.

Beginner trap
"I just won't move things" — impossible. Every function call and assignment moves unless you explicitly borrow or clone. You will fight this for a week, then it becomes intuitive.

The other trap: thinking clone() is free. It's not. It allocates and copies. In hot Solana paths, clone() on an account struct is a compute-unit fire.

Auditor's eye
Search for clone() in Solana code. For each one, ask:

Why was this cloned? Because the borrow checker forced it (the developer needed to hold a reference across a mutation)? If so, the clone may be stale by the time it's used.

Is the clone written back? A cloned struct that mutates but is never stored back is a state-update bug.

Is this in a hot path? Every clone costs heap allocation and memcpy.

Also search for .to_owned() (which is clone for &T → T) and .to_vec() (clone of a slice into a Vec) — same issues.

### Lesson 16 — Borrowing: how to use a value without taking it
You'll learn: The & reference — the way to read data without consuming it.

Moves are annoying: if every function call consumed its input, you couldn't do much with your data. So Rust has borrowing: temporarily give access to a value without transferring ownership.

```rust
fn main() {
    let name = String::from("Alice");
    let first_char = first(&name);       // borrow name
    println!("{} starts with {}", name, first_char);   // name still works
}

fn first(s: &String) -> char {
    s.chars().next().unwrap_or('?')
}
```

Key line: fn first(s: &String) — the parameter s is a reference to a String, not a String. This is a borrow: first gets to read the string, but doesn't own it. When first returns, the string is still owned by main.

And at the call site: first(&name) — the & takes a reference. This is called borrowing.

The analogy
You have a book. A friend wants to read a page. You let them borrow it — they read, then give it back. You never lose ownership. That's &.

If instead you gave them the book (moved it), you couldn't use it until they gave it back. That's the difference.

References don't move

```rust
fn main() {
    let s = String::from("hello");
    let r = &s;              // borrow, no move
    println!("{}", s);       // still works
    println!("{}", r);       // also works
}
```

Both s and r are usable. r is a reference to s.

Borrowed values are read-only by default

```rust
fn modify(s: &String) {
    // s.push_str("!");     // ERROR: cannot borrow `*s` as mutable
}
```

&String is an immutable borrow: it can be read, not written. To modify, you need &mut (next lesson).

The core rule: many readers OR one writer
The rule that makes Rust's safety work:

At any given time, you can have either any number of immutable references (&T), or exactly one mutable reference (&mut T) — never both.

In other words:

Many readers, no writer → OK.

One writer, no readers → OK.

Any overlap between reader and writer → compile error.

```rust
fn main() {
    let mut s = String::from("hello");

    let r1 = &s;         // OK: reader 1
    let r2 = &s;         // OK: reader 2
    println!("{} {}", r1, r2);

    // let m = &mut s;   // ERROR: cannot borrow `s` as mutable because it
    //                       is also borrowed as immutable by r1, r2
}
```

Once r1 and r2 go out of scope (after the println! uses them), you can take a mutable borrow. The compiler does lifetime analysis — it works out when each reference is "still alive" (used later) and enforces the rule only in that window.

Why this rule is the auditor's best friend
In C, a classic bug: you hold a pointer to a Vec item, then push more items. push may reallocate the entire buffer, and your pointer now points to freed memory. You get a use-after-free or data corruption.

Rust forbids this at compile time. If you hold a reference to an element, you cannot push — because push requires &mut, and you have &. The compiler saves you.

This rule is why Rust eliminates entire bug classes: iterator invalidation, data races, use-after-free. Those bugs literally cannot compile.

Reborrows and explicit scope control
Sometimes you need to end a borrow early. Use a block:

```rust
fn main() {
    let mut s = String::from("hello");

    {
        let r = &s;
        println!("{}", r);
    }   // r goes out of scope here

    s.push_str(" world");   // now OK: no active borrows
}
```

The inner { } limits the lifetime of the borrow.

What just happened
&T creates an immutable borrow: the value is read-only while borrowed.

Borrowing does not move — the original is still owned and usable.

At any time, either many &T or one &mut T, never both.

The compiler enforces this at compile time.

Try it

```rust
fn main() {
    let x = String::from("hello");
    let r = &x;
    x.push_str(" world");   // will this compile?
    println!("{}", r);
}
```

It won't. Read the compiler error. Explain to yourself why the rule makes sense: r might be looking at memory that push_str just reallocated.

Beginner trap
"I'll just use clone() to avoid the borrow." Yes, that works, and it costs memory and compute. If you're doing it in a loop over 10,000 items, that's a CU bomb.

"I'll use RefCell to escape the borrow checker." That moves the check to runtime, and violations panic. In audit work, RefCell is a DoS surface.

Auditor's eye
Grep Solana code for clone() and .to_vec(). Every one is likely a workaround for the borrow checker that costs compute. Now grep for RefCell — if you find it in on-chain code, read every use. A panic in borrow_mut is an attacker-triggerable abort.

### Lesson 17 — Mutable borrowing: &mut and the exclusive reference
You'll learn: How to modify data through a reference, and why &mut is called "exclusive."

Sometimes you need to change a value, and you don't want to move it in and out. So Rust gives you mutable references:

```rust
fn add_suffix(s: &mut String) {
    s.push_str("!");
}

fn main() {
    let mut s = String::from("hello");
    add_suffix(&mut s);
    println!("{}", s);           // "hello!"
}
```

fn add_suffix(s: &mut String) — the parameter s is a mutable reference to a String. The function can modify the string but not take ownership.

add_suffix(&mut s) — pass a mutable reference. Note the two things required: (a) s must be declared mut, and (b) you must pass &mut s, not just s.

Inside add_suffix, s.push_str(…) — this is a method that takes &mut self. s is &mut String, so it satisfies the requirement.

The "exclusive" in "exclusive reference"
&mut T is called an exclusive reference because while it exists, no other reference to the same value can exist:

```rust
fn main() {
    let mut v = vec![1, 2, 3];

    let m = &mut v;              // exclusive borrow
    m.push(4);                   // OK: we're modifying through m

    // let r = &v;               // ERROR: cannot borrow as immutable
    //                               while `m` is alive

    println!("{:?}", m);         // m is alive until here
}                                // after this, m goes out of scope
```

Same rule from Lesson 16, just focused on &mut: you cannot have &mut and & at the same time.

Why "one writer OR many readers, never both"
This is the fundamental data-race prevention. If you have one writer and one reader concurrently, the reader might see a half-written value. In C, you get data races and torn reads. Rust forbids it at compile time.

The rule applies even in single-threaded code, because the compiler can't reason about which references escape to threads. The rule is always enforced.

Getting a value "back" from &mut
&mut gives you read + write access through the reference:

```rust
fn double(x: &mut u64) {
    *x *= 2;        // dereference to modify
}

fn main() {
    let mut n = 5;
    double(&mut n);
    println!("{}", n);     // 10
}
```

*x — the dereference operator. x is &mut u64; *x is the u64 it points to. *x *= 2 means "multiply the value at x by 2."

For field access, you usually don't need to write * — Rust auto-dereferences:

```rust
fn main() {
    let mut pair = (1u64, 2u64);
    let p = &mut pair;
    p.0 = 100;         // auto-derefs: (*p).0 = 100
    println!("{:?}", pair);   // (100, 2)
}
```

Reborrows inside functions
Inside a function that takes &mut self (or any &mut T), you can pass a reborrow of the same reference to another function:

```rust
fn clear(s: &mut String) {
    s.clear();
}

fn reset(s: &mut String) {
    clear(&mut *s);   // reborrow
    s.push_str("reset");
}
```

&mut *s — reborrows. This is subtle and you'll meet it in library code; you don't need to write it often.

What just happened
&mut T is a mutable reference — read and write.

While a &mut T exists, no other references to the same value are allowed.

You need let mut x and &mut x at the call site.

*x dereferences to get the underlying value.

Try it
Write a function fn increment_all(v: &mut Vec<u64>) that adds 1 to every element of the vector. Call it with let mut v = vec![1, 2, 3] and print the result. It should be [2, 3, 4].

Then try to also println!("{:?}", v) inside the function while it's iterating. You'll hit the borrow checker. That's the design: you can't read the whole collection while you're writing one of its items.

Beginner trap
let mut x = 5; some_function(&x) — this passes &i32, not &mut i32, even though x is mutable. mut on the variable and &mut at the call site are two separate requirements. let mut x says "x's value can change"; &mut x says "give a reference that allows changing it."

Also: &mut is not transitive for struct fields. &mut self allows modifying fields directly, but if you need to pass a field as &mut to another function, you can — because Rust knows the field is part of the exclusively-borrowed struct.

Auditor's eye
&mut self methods on account structs are exactly what you want to audit for state correctness:

After the method returns, is the account state consistent?

Are all related fields updated, or is some field stale?

Are the access-control checks on this method's caller, or assumed to be done?

An Anchor handler taking &mut ctx.accounts.vault is doing exactly this: taking a mutable borrow of the deserialized account. Everything in the account struct is writable by that handler. So the handler must enforce whatever invariants protect those fields.

### Lesson 18 — clone, Copy, and when to use which
You'll learn: When you can copy a value instead of moving or borrowing it.

You've now seen three operations:

Move (default for most types): ownership transfers.

Borrow (& or &mut): temporary access, no transfer.

Copy (for types with Copy): an implicit bitwise copy.

There's also an explicit operation:

Clone (.clone()): an explicit, potentially expensive copy.

Copy — implicit, free, restricted
A type is Copy if all its fields are Copy and it doesn't own heap data. The integer types, bool, char, f64, and fixed-size arrays of Copy types are Copy.

Behavior: let b = a; copies the value. Both a and b are usable.

```rust
fn main() {
    let a: u64 = 5;
    let b = a;
    println!("{} {}", a, b);     // both work — a u64 is Copy
}
```

Clone — explicit, costed
Clone is a trait with a method .clone(). Any type can implement it, and it does whatever the author decided "copying" means for that type. For String, it means allocating new heap memory and copying the bytes.

```rust
fn main() {
    let a = String::from("hello");
    let b = a.clone();
    println!("{} {}", a, b);     // both work — String is Clone
}
```

The String is now duplicated in memory. Two separate allocations.

When to reach for which
Integers, bool, char — Copy; just use them. let b = a; works.

String, Vec, HashMap, user structs — Clone, but use it sparingly. Prefer borrowing.

Never .clone() in a hot loop without understanding the cost.

Never .clone() just to silence the borrow checker — that's often the start of a logic bug.

Adding Clone / Copy to your own types

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
struct Small {
    x: u64,
    y: u64,
}

#[derive(Clone, Debug, PartialEq)]
struct Big {
    name: String,
    data: Vec<u64>,
}
```

The #[derive(...)] attribute auto-generates implementations of those traits. #[derive(Clone)] gives .clone(). #[derive(Copy)] gives implicit copy.

Rule of thumb: You can only derive(Copy) if every field is Copy. Big above cannot be Copy because it contains a String.

A Solana-specific example

```rust
#[account]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

// Later in a handler:
let mut vault = ctx.accounts.vault.clone();
vault.balance += 100;
// BUG: the clone is modified, but ctx.accounts.vault is unchanged
```

This is a real bug class. ctx.accounts.vault is Account<Vault>, which wraps the deserialized struct. .clone() gives you a detached copy. Modifications to the clone do not persist — Anchor only writes back the account struct on exit() if you modified ctx.accounts.vault itself.

The fix:

```rust
let vault = &mut ctx.accounts.vault;
vault.balance = vault.balance.checked_add(100).ok_or(Error::Overflow)?;
```

Now mutations are on the account's struct, and they persist.

An auditor must flag .clone() on an account struct followed by mutation as a state-update bug unless the clone is explicitly being used for a computation that doesn't need to persist.

What just happened
Copy types (integers, bools, small structs) are implicitly copied and cheap.

Clone types (strings, vecs, big structs) require .clone() and cost real memory.

#[derive(...)] is how you opt your own types into these traits.

Cloning an account struct and mutating the clone is a Solana-specific bug class.

Try it
Define these three structs and try to make each Copy:

struct A { x: u64, y: u64 } — should succeed

struct B { name: String } — should fail (String is not Copy)

struct C { s: A, t: A } — should succeed (both fields are Copy)

Read each compiler error. The error for B will explain exactly why.

Beginner trap
"Do I just put Clone on everything to make errors go away?" This compiles, but generates unnecessary allocations and hides design problems. Every clone() is a decision. Make it deliberately.

Auditor's eye
For every .clone() on a Solana account struct, ask:

Is this clone necessary? Or did the developer clone to avoid a borrow conflict?

Is the clone used to compute, or does it represent intended state change? If the latter, the change won't persist. Bug.

Is this in a hot path? Cloning a large struct on every instruction is a CU cost.

For every struct that derives Copy, ask: does the code rely on Copy to make state changes local? If so, those changes vanish when the function returns.

## Week 4 — Data Modeling and Failure
### Lesson 19 — Option and Result: making failure visible
You'll learn: Why Rust doesn't have null, and how failures are explicit.

In many languages, functions can return null (or None, undefined, nil) to mean "no value," and can throw exceptions to mean "error." Both are invisible at the type level: you have to read the docs (or the source) to know a function might return null or throw.

Rust doesn't have null or exceptions. Instead:

Option<T> = "there might be a T, or there might be nothing"

Result<T, E> = "there's a T, or there's an error of type E"

Option<T>

```rust
fn find_first_even(numbers: &[u64]) -> Option<u64> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    let even = find_first_even(&[1, 3, 5, 4]);
    match even {
        Some(n) => println!("found: {}", n),
        None => println!("not found"),
    }
}
```

Option<u64> — the return type says: "this function returns either a u64 (wrapped in Some) or nothing (represented by None)." Option<u64> is enum { Some(u64), None }. It's just an enum.

Some(n) — the wrapper for a present value.

None — the absence of a value.

match — you must handle both cases. The compiler enforces it.

Result<T, E>

```rust
fn divide(a: u64, b: u64) -> Result<u64, String> {
    if b == 0 {
        return Err(String::from("division by zero"));
    }
    Ok(a / b)
}

fn main() {
    match divide(10, 2) {
        Ok(n) => println!("result: {}", n),
        Err(e) => println!("error: {}", e),
    }
}
```

Result<u64, String> — returns either Ok(u64) or Err(String). The E type is the error type; here it's String, but in real code it's usually a custom error enum.

Ok(n) — success with value n.
Err(e) — failure with error e.

match on a Result is the canonical way to handle it: either use the value or handle the error.

The ? operator: propagating errors
Verbose match-on-Result gets old fast. The ? operator says: "if this is Err, return that error to the caller; if it's Ok, unwrap and give me the value."

```rust
fn checked_sum(a: u64, b: u64) -> Result<u64, String> {
    let sum = a.checked_add(b).ok_or("overflow")?;   // ? propagates the error
    Ok(sum)
}
```

Break down a.checked_add(b).ok_or("overflow")?:

a.checked_add(b) → Option<u64> (Some(sum) or None).

.ok_or("overflow") → Result<u64, &str>: converts Some(sum) to Ok(sum) and None to Err("overflow").

? → if the result is Err, returns it immediately from checked_sum. If Ok, gives us the value inside.

So checked_sum returns Err("overflow") if the addition overflowed, or Ok(sum) otherwise.

? is the most important operator in Rust for auditing. It is how a fallible operation fails gracefully — as a returned error, not a panic.

.unwrap() and .expect()
You can also extract a value from Option/Result by panicking on failure:

```rust
fn main() {
    let x: Option<u64> = Some(5);
    let y = x.unwrap();          // gives 5

    let z: Option<u64> = None;
    // let bad = z.unwrap();     // PANICS
}
```

.unwrap() — if Some(v) or Ok(v), gives v. If None or Err(e), panics with a generic message.

.expect("message") — same, but panics with your message.

Both are red flags in audit code. A panic aborts the instruction and burns all remaining compute. If the input was attacker-controlled, this is a DoS finding.

The safe versions:

unwrap_or(default) — give a default value

unwrap_or_else(|| compute()) — compute a default lazily

unwrap_or_default() — use Default::default()

ok_or(error)? — convert Option into Result and propagate

ok_or_else(|| make_error())? — same, lazily

When unwrap() is OK
.unwrap() is fine when the failure is genuinely impossible and the panic documents that.

```rust
// Safe: parsing a string literal we wrote ourselves
let three: u64 = "3".parse().unwrap();

// Safe: we just checked it isn't None
if let Some(x) = maybe {
    let y = maybe.unwrap();   // safe but pointless — use `x` directly
}
```

In audit work, "genuinely impossible" means provable from the code, not "the developer assumed it." When you see .unwrap() on a user-supplied input or a deserialization result, that's almost always a finding.

What just happened
Option<T> represents "value or nothing"; Result<T, E> represents "success or error."

Both are enums; match handles them exhaustively.

? propagates errors upward — the clean way to fail.

unwrap() and expect() panic on failure — audit flags when on user input.

Try it
Write fn checked_div(a: u64, b: u64) -> Result<u64, String>:

If b == 0, return Err("division by zero").

Otherwise, return Ok(a / b).

Then write a main that calls it with (10, 2) and (10, 0) and prints the results. Then rewrite it to use checked_div(...).ok_or(...) to reduce the code.

Beginner trap
Beginners often .unwrap() to "get past" a compiler warning. That's how DoS bugs are born. When the compiler tells you a value is Option or Result, that's the compiler telling you to handle the failure case. Handle it.

Auditor's eye
Grep for .unwrap() and .expect() — every one is a candidate. Then classify:

On a compile-time-known constant? Fine.

On a Result from a system call that "can't fail"? Suspicious — why can't it? Prove it.

On user input, deserialized data, or oracle data? Finding. That's a DoS.

Also grep for .ok_or(...) and .ok_or_else(...) — these are the good patterns. A codebase with zero ok_or and many unwrap is telling you something.

### Lesson 20 — Pattern matching: match, if let, and let-else
You'll learn: The multiple ways to destructure and check values in Rust.

You've seen match in Lesson 9. It's the most powerful way to inspect a value:

```rust
fn describe(result: Result<u64, String>) {
    match result {
        Ok(0) => println!("success: zero"),
        Ok(n) if n > 100 => println!("success: huge"),
        Ok(n) => println!("success: {}", n),
        Err(ref e) if e == "timeout" => println!("transient error"),
        Err(e) => println!("fatal: {}", e),
    }
}
```

Notice:

Ok(0) — a literal pattern.

Ok(n) if n > 100 — a guard (the if clause). The arm only matches if the guard is true.

Ok(n) — captures the inner value in n for the body.

Err(ref e) — ref borrows the captured value instead of moving it.

Err(e) — captures by move.

match is exhaustive. You must handle every case. This is one of Rust's strongest safety features.

if let — for one-case matching
When you only care about one variant, match is verbose. Use if let:

```rust
fn main() {
    let maybe: Option<u64> = Some(5);
    if let Some(n) = maybe {
        println!("got {}", n);
    } else {
        println!("nothing");
    }
}
```

if let Some(n) = maybe { … } — "if maybe matches Some(n), run this block with n bound." The else is optional.

Warning: if let does not check exhaustiveness. if let Some(n) = maybe { … } without an else silently does nothing if maybe is None. In audit work, this is a silent failure — a common finding.

while let — loop while a pattern matches

```rust
fn main() {
    let mut stack = vec![1, 2, 3];
    while let Some(x) = stack.pop() {
        println!("{}", x);
    }
}
```

Loops until pop() returns None.

let-else — early return on failure
Sometimes you want to destructure or bail out:

```rust
fn process(maybe: Option<u64>) -> Result<(), ()> {
    let Some(value) = maybe else {
        return Err(());
    };
    // `value` is u64 here
    println!("{}", value);
    Ok(())
}
```

let Some(value) = maybe else { … }; — "if maybe is Some(value), bind value and continue. Otherwise, run the else block, which must diverge (return, break, continue, or panic!)."

This is cleaner than a match when the failure path is short. It's a newer feature (Rust 1.65+), so older codebases may use match instead.

match with ranges and bindings

```rust
fn grade(score: u64) -> &'static str {
    match score {
        0..=59 => "F",
        60..=69 => "D",
        70..=79 => "C",
        80..=89 => "B",
        90..=100 => "A",
        _ => "invalid",
    }
}
```

The _ arm catches out-of-range scores (like 150). On audit, an _ => "invalid" arm might be a silent acceptance of invalid input. Look at what the arm actually returns — does it return an error, or does it do the safe thing? A match on a user-provided score that returns "invalid" might be fine (just a label), but a match on an instruction tag that returns Ok(()) for the default arm is a critical bug.

What just happened
match handles many cases exhaustively; guards (if after pattern) add conditions.

if let handles one case, non-exhaustively — missing cases silently do nothing.

let-else destructures or bails out early.

_ is the wildcard; be suspicious of _ => {} that silently accepts unknown input.

Try it
Write fn classify(opt: Option<i32>) -> String that returns:

"negative" if Some(n) with n < 0

"zero" if Some(0)

"positive" if Some(n) with n > 0

"empty" if None

Use one match expression.

Then rewrite it using if let chains and observe the code gets messier — that's why match exists.

Beginner trap
Using if let in an instruction dispatcher. If if let Some(x) = … is checking "is this a deposit?" and you don't have an else that errors on "unknown instruction," the program silently does nothing for unknown instructions. That's often a finding.

Another trap: using _ as a catch-all in a security-critical match and returning Ok(()) or true. When auditing, every _ => … is a potential silent-accept.

Auditor's eye
Read every match in a codebase and answer:

Are all real cases covered, or does _ catch unhandled ones?

Do any arms return Ok(()), true, or Default::default() without doing work?

Are there guards (if) that might be missed by some inputs?

Does if let have an else that errors? If not, missing cases are silent.

The most common finding: an instruction dispatcher with _ => Ok(()), which silently accepts every unknown instruction. The correct pattern is _ => return Err(Error::UnknownInstruction).

### Lesson 21 — Custom error types
You'll learn: How to define your own error types, and why error richness matters.

String errors (Result<T, String>) are fine for tiny programs but bad for real protocols:

Strings are expensive — allocating and formatting on-chain is CU-hungry.

Strings aren't matchable — a caller can't tell "which" failure happened.

Strings don't fit in Solana error codes — Solana wants u32 error codes.

So real protocols use custom error enums:

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
enum VaultError {
    Unauthorized,
    InsufficientFunds { needed: u64, available: u64 },
    MathOverflow,
    MathUnderflow,
    ZeroAmount,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultError::Unauthorized => write!(f, "unauthorized"),
            VaultError::InsufficientFunds { needed, available } =>
                write!(f, "need {}, have {}", needed, available),
            VaultError::MathOverflow => write!(f, "math overflow"),
            VaultError::MathUnderflow => write!(f, "math underflow"),
            VaultError::ZeroAmount => write!(f, "zero amount"),
        }
    }
}

fn withdraw(total: u64, amount: u64) -> Result<u64, VaultError> {
    if amount == 0 {
        return Err(VaultError::ZeroAmount);
    }
    if amount > total {
        return Err(VaultError::InsufficientFunds { needed: amount, available: total });
    }
    total.checked_sub(amount).ok_or(VaultError::MathUnderflow)
}
```

Break it down:

enum VaultError { … } — an enum listing the possible error kinds. Each variant can carry data (InsufficientFunds { needed, available }).

#[derive(Debug, Clone, Copy, PartialEq)] — auto-implements debugging, cloning, copying, and equality. Required for most error enums.

impl fmt::Display for VaultError { … } — implements the "formatted string" trait. write!(f, "…") writes into the formatter. This is how println!("{}", error) prints something readable.

total.checked_sub(amount).ok_or(VaultError::MathUnderflow) — checked_sub returns Option<u64>; ok_or turns None into Err(MathUnderflow). So this returns Ok(difference) or Err(MathUnderflow).

Propagating custom errors with ?

```rust
fn deposit_and_log(total: u64, amount: u64) -> Result<u64, VaultError> {
    let new_total = total.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    Ok(new_total)
}
```

The ? works with any error type. If checked_add returned None, ok_or(VaultError::MathOverflow) gives Err(MathOverflow), and ? returns it. If it succeeded, ? unwraps to the value.

Converting between error types
Sometimes your function returns VaultError but calls a function returning ParseIntError. You can convert:

```rust
impl From<std::num::ParseIntError> for VaultError {
    fn from(_: std::num::ParseIntError) -> Self {
        VaultError::MathOverflow    // or a dedicated BadInput variant
    }
}
```

With this impl, ? automatically converts ParseIntError into VaultError. Rust calls .into() for you.

Solana-specific: ProgramError
On Solana, error types need to convert to ProgramError, which uses u32 codes:

```rust
impl From<VaultError> for solana_program::program_error::ProgramError {
    fn from(e: VaultError) -> Self {
        solana_program::program_error::ProgramError::Custom(e as u32)
    }
}
```

This lets ? in a handler returning ProgramResult (which is Result<(), ProgramError>) work seamlessly with functions returning VaultError.

What just happened
Custom errors are enums that describe the possible failures.

Each variant can carry context (like needed and available).

Display makes them printable; From makes ? conversions automatic.

On Solana, errors map to ProgramError with u32 codes.

Try it
Define a struct Account { balance: u64 } and an error enum:

```rust
enum AccountError {
    InsufficientFunds { needed: u64, available: u64 },
    Overflow,
    ZeroAmount,
}
```

Write two methods:

fn deposit(&mut self, amount: u64) -> Result<(), AccountError>

fn withdraw(&mut self, amount: u64) -> Result<(), AccountError>

Both use checked_add/checked_sub and return the right errors. No unwrap.

Beginner trap
Rich error variants are tempting but not free. On Solana, Custom(u32) is the only variant that can leave the program. So the elaborate VaultError gets squashed to a u32 code at the boundary. The caller only sees the code — so pick codes carefully and document them. An auditor cares because an undocumented error code means the caller can't distinguish "insufficient funds" from "math overflow" — that could hide an exploit path.

Auditor's eye
Every error variant tells you what the author was worried about. Ask:

Is there a variant for every failure mode? A missing variant means some failures are being silently misreported (e.g., everything becoming Error::Unknown).

Is the error path reachable? A variant that's declared but never returned is dead weight, but a variant that's returned without actually failing is a bug.

Are errors distinguishable to the caller? If InsufficientFunds and Overflow both map to the same u32 code, the caller can't react correctly.

### Lesson 22 — Collections: Vec and HashMap
You'll learn: The two dynamic collections you'll see most often.

Vec<T> and HashMap<K, V> are the two most common heap collections in Rust.

Vec<T> — a growable array

```rust
fn main() {
    let mut v: Vec<u64> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);

    println!("len = {}", v.len());          // 3
    println!("first = {}", v[0]);           // 10
    println!("{:?}", v);                    // [10, 20, 30]

    v.pop();                                 // removes 30
    println!("{:?}", v);                    // [10, 20]
}
```

Vec<u64> — a vector (growable array) of u64.

Vec::new() — creates an empty vector.

v.push(x) — appends to the end.

v.pop() — removes and returns the last element (as Option<T>).

v.len() — number of elements.

v[0] — indexing. Panics if out of bounds.

v.get(0) — safe indexing. Returns Option<&T>.

The macro vec![…] creates a vector from a list:

```rust
let v = vec![1, 2, 3];
```

Iterating

```rust
let v = vec![10, 20, 30];

// Borrow each element
for x in &v {
    println!("{}", x);
}

// Consume the vector (elements moved out)
for x in v {
    println!("{}", x);
}

// Mutate each element
let mut v = vec![10, 20, 30];
for x in &mut v {
    *x *= 2;
}
// v is now [20, 40, 60]
```

The three forms (&v, v, &mut v) mirror the three reference types: shared borrow, move, exclusive borrow.

HashMap<K, V> — key-value store

```rust
use std::collections::HashMap;

fn main() {
    let mut map: HashMap<String, u64> = HashMap::new();
    map.insert("alice".to_string(), 100);
    map.insert("bob".to_string(), 50);

    println!("{:?}", map.get("alice"));    // Some(&100)
    println!("{:?}", map.get("carol"));    // None

    // Insert or update
    *map.entry("alice".to_string()).or_insert(0) += 10;
    println!("{}", map["alice"]);           // 110 — panics if key missing

    // Safe lookup
    if let Some(balance) = map.get("bob") {
        println!("bob has {}", balance);
    }
}
```

HashMap<K, V> — a map from keys to values.

map.insert(k, v) — inserts or overwrites.

map.get(&k) — returns Option<&V>.

map.entry(k).or_insert(v) — gets the entry for k, inserting v if absent. Returns &mut V for modification.

map[&k] — panics if the key is missing. Use .get() in audit code.

Note: HashMap requires use std::collections::HashMap; — imports must be declared.

What's not in HashMap? Determinism.
HashMap iterates in arbitrary order that changes between runs. On Solana:

Iterating a HashMap is non-deterministic across validators, breaking consensus.

For on-chain storage, HashMap is essentially never used for account state.

BTreeMap<K, V> iterates in sorted key order — deterministic. Use it when you need ordered iteration.

Vec for account lists
On Solana, account lists from the transaction are received as &[AccountInfo] — a slice (not a Vec). You can iterate it or convert it:

```rust
let accounts: &[AccountInfo] = ctx.remaining_accounts;
for acc in accounts {
    println!("{}", acc.key);
}
```

Converting with .to_vec() clones the whole slice — a compute cost. Usually unnecessary; iterate the slice directly.

What just happened
Vec<T> is a growable array; push, pop, len, [] indexing (panics on out-of-bounds), .get() (safe).

HashMap<K, V> is a key-value store; .get() returns Option, [] panics.

HashMap iteration is non-deterministic — dangerous on-chain.

Try it
Build a Vec<u64> of [5, 3, 8, 1, 9]. Write:

fn sum(v: &[u64]) -> u64 — sums using .iter().

fn max(v: &[u64]) -> Option<u64> — returns the max, None if empty.

Then build a HashMap<&str, u64> mapping "alice" → 100, "bob" → 50. Write fn get_or_zero(map: &HashMap<&str, u64>, key: &str) -> u64 that returns the value or 0.

Beginner trap
v[i] panics on out-of-bounds. In audit code, v[i] on a Vec whose length is user-controlled is a DoS. Use .get(i) with proper handling, or enforce a length check before indexing.

HashMap iteration is non-deterministic. If you write code that iterates a HashMap and expects an order, it will silently differ between runs. On Solana, that's a consensus bug. Use BTreeMap for determinism.

Auditor's eye
For every Vec:

Can the length be attacker-controlled? If yes, every index is a potential panic, and iteration is a CU bomb.

Can it grow unboundedly? Account size is limited; growing a Vec beyond a bound can fail serialization.

Are there duplicate elements? If the Vec is a list of accounts or keys, duplicates can cause double-counting.

For every HashMap:

Is it used on-chain? Rare but worth checking for iteration-order bugs.

Are keys validated? An unchecked insert can overwrite a legitimate entry.

Is .get() handled properly (not unwrapped on user input)?

## Week 5 — Solana, From Zero
You now know enough Rust to read Solana program code. This week is about understanding the domain — what a Solana program actually is, how accounts work, and how Anchor wraps it all.

If you've never written a smart contract in any language, do not skip these lessons. Read each one slowly.

### Lesson 23 — What Solana actually is (and what it isn't)
You'll learn: The mental model of a Solana program, before touching any code.

The basic idea
Solana is a blockchain — a distributed ledger replicated across many computers (validators). It supports programs, which are pieces of code deployed to the chain that anyone can call by sending a transaction.

Think of it like this:

A program is like a vending machine. It sits there doing nothing until someone uses it.

A transaction is like a purchase: a user submits instructions to the program.

State is the machine's inventory, stored in accounts.

Key concepts, with analogies
Programs are stateless. The code of a program doesn't hold state. It only reads and writes accounts. This is the single biggest shift from Ethereum, where a contract holds its own storage.

Analogy: A vending machine doesn't remember who bought what. It has stock (accounts) that it modifies when you buy (transaction), but its hardware (program) is unchanged.

Accounts are the state. Everything lives in accounts: user wallets, token mints, token balances, protocol state, oracle data — all accounts. An account is a file with:

An address (its ID, like 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU — a 32-byte public key).

An owner (which program controls it).

Data (a byte array — the actual state).

Lamports (SOL balance in the smallest unit).

Analogy: An account is a file in a filesystem. The address is the filename. The owner is the program that's allowed to write to it. The data is the file's contents. The lamports are a rent deposit.

Programs read and write accounts. When a transaction calls a program, it passes a list of accounts. The program reads their data, modifies it, and the runtime persists the changes.

Analogy: A transaction is like a form: "vending machine, please modify accounts A, B, and C." You specify which accounts the transaction will touch in advance. The program can't touch accounts it wasn't given.

That last point is crucial. Every account a program reads or writes must be declared in the transaction. This is a form of static analysis — the runtime knows exactly what state a transaction can affect before running it.

What a transaction looks like
A transaction has:

A list of instructions — each is "call program P with accounts [A, B, C] and data bytes D."

A list of signatures — cryptographic proofs that certain accounts authorized this transaction.

If the program is going to move a user's tokens, the user must sign the transaction. The runtime checks the signatures against the declared signers.

Analogy: A transaction is a sealed envelope containing instructions. The signatures are stamps on the envelope. The runtime checks the stamps.

What can go wrong (the audit lens)
Given this model, the audit questions are:

Is every account validated? The program received A — is it really the vault, or could the attacker pass a fake account with the same name?

Is the owner checked? Account A has owner P. Is P the program we expect? An attacker can create an account with similar data but a different owner.

Are the signatures checked? The transaction says "user X signed." Does the program verify this?

Are the PDAs derived correctly? Some accounts are derived from seeds — the program must re-derive and check the address matches, or an attacker passes a different account.

That last one is Solana-specific and central. We'll cover it in Lesson 26.

What just happened
A Solana program is stateless code; state lives in accounts.

An account has an address, owner, data, and lamports.

A transaction specifies which accounts to touch, with signatures for authorized signers.

Every account must be validated (correct address, owner, and data) by the program.

Beginner trap
Coming from Ethereum, you'll expect a "contract with storage." Solana doesn't work that way. A Solana program's state is in accounts, each of which the program does not control directly — the program can only modify accounts it's been passed in the transaction, and only if it has authority.

Auditor's eye
When you look at a Solana instruction handler, the very first question is: what accounts does it take, and what is it assuming about them? That assumption is the audit surface. If the handler assumes "the account at index 0 is the vault, owned by this program" without checking, an attacker can pass a fake vault.

### Lesson 24 — Accounts: the file system of Solana
You'll learn: The structure of a Solana account and why each field matters for security.

An account has these fields:

Field	Meaning
key	32-byte address (public key)
lamports	SOL balance in the smallest unit
owner	The program that controls this account
data	The account's byte array (its state)
executable	Is this a program (true) or data account (false)?
rent_epoch	Deprecated rent-collection timestamp
The owner field is the security boundary
A program can only modify accounts it owns. If an account's owner is Program A, only Program A can change its data or deduct its lamports.

This is the fundamental security boundary on Solana. When you audit an instruction, every account must be checked against its expected owner.

```rust
// Pseudo-code of what a handler should check:
// 1. Is this account's owner == my program ID?
// 2. Is the account's data what I expect (discriminator, size, structure)?
// 3. Is the account the address I expected (a specific key or a PDA)?
```

If a check is skipped, an attacker can pass an account they own, with crafted data. That's the classic Solana vulnerability: missing owner check.

System-owned vs. program-owned accounts
System program (11111111111111111111111111111111) owns user wallets and any account that hasn't been assigned to a program.

Your program owns accounts you create for yourself.

SPL Token program owns token mints and token accounts.

Associated Token Account program owns ATAs (the standard way to store a user's tokens).

Every account has exactly one owner (or is unowned on creation). When a handler expects an account to be a token account, that account's owner must be the SPL Token program. When it expects to be a vault, its owner must be your program.

The data field is your state
For a program-owned account, data is the byte array that holds state. The layout is entirely up to your program. But standard patterns exist:

Anchor: The first 8 bytes are a discriminator — a hash of the account type's name that identifies the struct. The rest is the serialized struct data.

```text
[0..8]   discriminator (e.g., "Vault" hashed)
[8..40]  authority: Pubkey (32 bytes)
[40..48] total_deposited: u64 (8 bytes, little-endian)
[48..49] locked: bool (1 byte)
...
```

Raw Rust (no Anchor): You define your own layout, often with a version byte or discriminator, and use Borsh or bincode to serialize.

Audit question: Does the program verify the discriminator before reading the struct? If not, an account of a different type, with the same size, can be interpreted as this type — a type-confusion bug.

The lamports field
Lamports are the SOL balance (1 SOL = 1,000,000,000 lamports). They belong to the owner of the account, not the account itself, conceptually. If Program A owns account X, Program A can deduct lamports from X (paying out to another account).

Audit question: When the program pays out SOL, does it verify the destination account? An unchecked payout can drain the program.

Rent and account size
Accounts must maintain a minimum lamport balance ("rent") proportional to their data size. When creating an account, you must fund it with enough lamports. If the balance drops below the minimum, the account may be purged.

For audit: account creation must compute the right size and fund it correctly. Underfunding causes the account creation to fail; over-sizing wastes lamports.

What just happened
An account has a key, lamports, owner, data, executable flag.

Only the owner program can modify the account's data or lamports.

Every account check is a security boundary.

Anchor accounts have an 8-byte discriminator in their data.

Try it (no code, thinking)
Consider an instruction Withdraw that takes two accounts: vault and user. What must the program check about:

vault's owner (should be this program, to prevent using another program's account as a vault)

vault's discriminator (should be Vault, to prevent type confusion)

vault's PDA derivation (if vault is a PDA, must re-derive and check)

user's signature (should be signed, to prevent unauthorized withdrawals)

vault.authority's match to user (or whatever authority model the vault uses)

If any of these is skipped, an attacker can drain the vault.

Beginner trap
"Accounts are passed in a list, so the program must trust them." No — the program is responsible for validating each account. The runtime doesn't validate that the account at index 0 is really a Vault; it just passes the bytes. Trust nothing.

Auditor's eye
For every account parameter in every instruction, ask:

What type is it expected to be?

What check enforces that type? (owner, discriminator, size, PDA derivation)

What happens if the attacker passes a fake account with attacker-controlled data and owner?

The answer to the third question is often "the program trusts it," which is a finding.

### Lesson 25 — Program Derived Addresses (PDAs): how programs own accounts
You'll learn: The most Solana-specific concept — how programs create accounts they own, without a private key.

The problem
A user's wallet is an account with a public/private keypair. The user controls it because they have the private key.

But some accounts should not have a private key — they should be controlled only by a program. For example: a program's vault, a protocol's config, a user's position.

How does a program "own" such an account without any keypair?

The solution: PDAs
A PDA (Program Derived Address) is an address that:

Has no corresponding private key (it's "off the ed25519 curve" — a term from the underlying cryptography).

Is derived deterministically from the program ID and a set of "seeds" (arbitrary bytes).

Analogy: A PDA is like a PO box at the post office. The post office (the program) can receive mail at that box, but no one has the key to open it. The program can "prove" it controls the box by showing that the address was derived from its own ID and the right seeds.

How a PDA is derived

```rust
// Pseudo-code
let (pda, bump) = Pubkey::find_program_address(
    &[b"vault", user.key().as_ref()],   // seeds
    program_id,                          // the program that "owns" it
);
```

seeds — an array of byte slices. Conventionally includes:

A string label — "vault", "config", "position" — to distinguish different PDAs.

Account keys — the user's pubkey, a mint, etc. — to make this PDA unique per user/mint.

Sometimes a bump byte — a single byte that makes the derived address fall off the curve.

program_id — the program that will "own" this PDA. This binds the PDA to the program: only this program can use its ID to derive and sign for the PDA.

Return value (pda, bump) — the PDA's address and the bump seed that made it valid. The bump is typically stored in the account or passed back when re-deriving.

Why seeds matter
Seeds ensure each PDA is unique. Two different PDAs derive different addresses if any seed differs:

```text
PDA("vault", alice) → 7xKXtg...
PDA("vault", bob)   → 9aBcD...
PDA("config")       → 5mNpQ...
```

This is how a protocol stores "alice's vault" at a deterministic address. Given alice's pubkey and the program ID, you can compute where her vault should be — even if you have no idea what's stored there yet.

Signing with a PDA
A PDA has no private key, so it can't sign transactions the way a user can. But a program can "sign" for its own PDAs using CpiContext::new_with_signer:

```rust
let seeds = &[b"vault", user.key().as_ref(), &[bump]];
let signer = &[&seeds[..]];
let ctx = CpiContext::new_with_signer(
    token_program.to_account_info(),
    Transfer { from: vault_ata, to: user_ata, authority: vault_pda },
    signer,
);
```

The runtime verifies: "this CPI is being made by the program that owns the PDA, and the seeds match." If they do, the PDA's authority is treated as signed.

This is how a program transfers tokens out of its own vault. The vault is a PDA; the program signs for it with seeds; the SPL Token program honors the transfer.

The security rule: always re-derive and check
When an instruction receives a PDA account, it must re-derive the PDA and check the address matches:

```rust
// Anchor does this with seeds constraint:
#[account(
    mut,
    seeds = [b"vault", user.key().as_ref()],
    bump,
)]
pub vault: Account<'info, Vault>,
```

The seeds and bump constraints make Anchor derive the PDA at runtime and check that ctx.accounts.vault.key() matches. Without this check, an attacker can substitute any account with the right data layout but a different address — for example, another user's vault, or a fake one they created.

This is a real vulnerability class: "missing PDA validation." Every PDA that an instruction uses must be checked, either via seeds in Anchor, or via Pubkey::find_program_address + require! comparison in raw Rust.

What just happened
A PDA is an address derived from seeds and a program ID, with no private key.

PDAs are how programs own accounts (their vaults, configs, user positions).

A program can "sign" for its PDAs using CpiContext::new_with_signer.

Always re-derive and check the PDA address — otherwise an attacker substitutes a different account.

Try it (thinking, not code)
If a handler uses a PDA with seeds [b"user_position", user.key()] and the check is missing, what can an attacker do?

Answer: They can pass a user_position account for a different user (which has the same struct layout) as the user_position for the current user. The program would then debit or credit the wrong user's position. Result: theft or corruption of user state.

Beginner trap
"You can't sign with a PDA, so how does it authorize anything?" — The program that owns the PDA signs on its behalf, using the seeds. This is implicit authorization: the runtime trusts that if a program can produce the correct seeds, it's authorized.

The critical corollary: the program must not use attacker-controlled seeds. If a handler uses seeds derived from a user-supplied pubkey without checking that the user is authorized to use that key in the seeds, an attacker can substitute a different pubkey.

Auditor's eye
For every PDA in an instruction:

Are the seeds correct? Do they uniquely identify the intended account?

Is the bump stored or re-derived? If re-derived, is the same bump used everywhere?

Is the PDA actually validated? Is there a seeds = ... constraint, or an explicit require!(pda == expected)?

Can the attacker manipulate the seeds? If any seed is user-supplied without validation, attacker can pass a different PDA.

A PDA without a validation check is a critical finding.

### Lesson 26 — Reading an Anchor program, line by line
You'll learn: How to read a typical Anchor handler top to bottom.

Anchor is a framework for writing Solana programs. It hides a lot of boilerplate, and it uses attribute macros (like #[derive(Accounts)]) to generate validation code. You must be able to read both the author's code and the generated checks.

Here's a realistic example:

```rust
use anchor_lang::prelude::*;

declare_id!("Va1111111111111111111111111111111111111111");

#[program]
pub mod vault {
    use super::*;

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;

        let new_total = vault.total.checked_add(amount).ok_or(Error::Overflow)?;
        vault.total = new_total;

        // Transfer `amount` from user to vault's token account
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::Transfer {
                from: ctx.accounts.user_token.to_account_info(),
                to: ctx.accounts.vault_token.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        );
        token::transfer(cpi_ctx, amount)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, Vault>,

    #[account(mut, has_one = authority)]
    pub vault_token: Account<'info, TokenAccount>,

    pub authority: SystemAccount<'info>,

    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub user_token: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[account]
pub struct Vault {
    pub authority: Pubkey,
    pub total: u64,
}
```

Let's read this as an auditor.

The program module

```rust
#[program]
pub mod vault {
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> { … }
}
```

#[program] marks this module as the program.

pub fn deposit(ctx: Context<Deposit>, amount: u64) — a handler. ctx contains all the accounts (validated per Deposit struct); amount is instruction data from the caller.

Returns Result<()> — Ok(()) on success, any error aborts the transaction.

The account struct

```rust
#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"vault", user.key().as_ref()], bump)]
    pub vault: Account<'info, Vault>,
    …
}
```

The #[derive(Accounts)] macro generates all the validation code. For each field, the attributes specify constraints:

Account<'info, Vault> — this account must be owned by this program and its data must deserialize as Vault (with the correct discriminator). Generated check.

mut — this account must be writable in the transaction (the runtime passed a writable account). Generated check.

seeds = [b"vault", user.key().as_ref()], bump — this account must be a PDA derived from those seeds with the canonical bump. Generated check: re-derives and compares.

TokenAccount — this account must be owned by the SPL Token program and its data must deserialize as a TokenAccount. Generated check.

SystemAccount — this account must be owned by the System program. Generated check.

Signer — this account must have signed the transaction. Generated check.

Program<'info, Token> — this account must be the SPL Token program (checked by program ID). Generated check.

has_one = authority — this account's authority field must equal the authority account in this struct. Generated check.

The audit question for each field is: is the constraint appropriate for what the handler does with it?

Now the crucial part — has_one = authority does NOT check that authority signed. It only checks that vault_token.authority == ctx.accounts.authority.key(). Whether authority is a signer is determined elsewhere — in this case, authority is SystemAccount<'info> (not Signer), so it is not required to sign.

This is a realistic finding candidate: the handler allows any account whose key equals vault_token.authority to authorize the transfer — but authority is not a signer, so the CPI token::transfer with authority: ctx.accounts.user.to_account_info() will fail (since user IS a signer, but the transfer uses user's signature to move tokens from user_token, which is fine; the check on authority is just data equality).

Wait, let me reread. has_one = authority on vault_token means vault_token.authority == ctx.accounts.authority.key(). Since vault_token is the destination of the deposit (tokens go into it), its authority field is irrelevant to this deposit — the SPL Token program doesn't check the destination's authority for a transfer into it. So this check is essentially a no-op for this instruction. It might be intended for a future withdraw, but as written, it doesn't protect anything for deposit.

A real auditor would flag this as "unnecessary or misleading constraint; document intent or remove." Or, more likely, flag that the destination token account's authority isn't meaningfully constrained, and ask what invariant the deposit is supposed to enforce.

This is what auditing looks like: reading the constraints against what the code does, and noticing discrepancies.

The handler body

```rust
let vault = &mut ctx.accounts.vault;
let new_total = vault.total.checked_add(amount).ok_or(Error::Overflow)?;
vault.total = new_total;
```

&mut ctx.accounts.vault — mutable borrow of the deserialized Vault struct.

checked_add — safe addition. Good.

ok_or(Error::Overflow)? — propagate error. Good.

vault.total = new_total — the mutation will be written back to the account when the handler returns.

This is the state-change pattern. The borrow must be &mut, the addition checked, and the write-back automatic. If any of these is missing, it's a bug.

Then the CPI:

```rust
let cpi_ctx = CpiContext::new(
    ctx.accounts.token_program.to_account_info(),
    token::Transfer {
        from: ctx.accounts.user_token.to_account_info(),
        to: ctx.accounts.vault_token.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    },
);
token::transfer(cpi_ctx, amount)?;
```

The CPI calls the SPL Token program to transfer from user_token to vault_token, authorized by user.

user is Signer<'info>, so the runtime ensures user signed. Good.

The transfer uses amount — the raw instruction parameter.

Audit question: Is amount checked against user_token.amount? No — but the SPL Token program will fail the transfer if the user doesn't have amount tokens. That's not a vulnerability — the underlying program protects it.

But: is amount checked for zero? No. A zero-amount deposit isn't a security hole here, but it wastes CU and might be undesirable for state (e.g., a position record for zero). Minor finding (usually Low).

What just happened
Anchor handlers take Context<Accounts> and instruction data, return Result<()>.

The Accounts struct has constraints that generate runtime checks.

Read every constraint and ask: what does it actually enforce?

Read every handler body and ask: does it validate the state changes against the constraints?

Beginner trap
Seeing Account<'info, Vault> and assuming "the type is checked." It is — for owner and discriminator. But it does not check the address is a specific key. For that you need seeds = [...] (PDA) or a constraint = ... expression. The type tells you what shape the data is; the constraints tell you what specific account it is.

Auditor's eye
For every handler, produce this checklist:

Every account: which constraint validates it? (owner, discriminator, PDA, signer, program ID)

Every mut account: is the handler actually modifying it? If not, why is it mut?

Every signer: what action does it authorize? Is it checked against the account it's controlling?

Every arithmetic operation: is it checked_? What are the bounds?

Every CPI: which program ID is verified? What accounts can it reach?

Every &mut state change: does it leave the account consistent?

The deposits are the easy part. The state invariants are the hard part.

### Lesson 27 — Reading raw Solana (no Anchor)
You'll learn: What happens when there's no Anchor to generate checks — and why this is the higher-risk surface.

Some Solana programs use raw Rust with the solana_program crate instead of Anchor. These programs must do every check manually. That's more code, more to audit, and — historically — more vulnerabilities.

Here's the skeleton of a raw Solana program:

```rust
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // 1. Parse the instruction discriminator
    if instruction_data.is_empty() {
        return Err(ProgramError::InvalidInstructionData);
    }
    match instruction_data[0] {
        0 => deposit(program_id, accounts, &instruction_data[1..]),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn deposit(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let account_iter = &mut accounts.iter();
    let vault_account = next_account_info(account_iter)?;
    let user = next_account_info(account_iter)?;
    let _system_program = next_account_info(account_iter)?;

    // 2. Parse instruction data
    let amount = u64::from_le_bytes(data.try_into().map_err(|_| ProgramError::InvalidInstructionData)?);

    // 3. VERIFY ownership
    if vault_account.owner != program_id {
        return Err(ProgramError::IncorrectProgramId);
    }

    // 4. VERIFY signer
    if !user.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // 5. Deserialize state
    let mut vault_data = vault_account.try_borrow_mut_data()?;
    let vault = Vault::try_from_slice(&vault_data)?;

    // 6. Checked arithmetic + update
    let new_total = vault.total.checked_add(amount).ok_or(ProgramError::InvalidArgument)?;
    let vault = Vault { total: new_total, ..vault };
    vault.serialize(&mut &mut vault_data[..])?;

    Ok(())
}
```

Read every numbered step as an audit checkpoint.

Step-by-step audit
1. Instruction discriminator dispatch. match instruction_data[0] { 0 => …, _ => Err(...) } — good: unknown instructions error rather than silently return Ok. If the _ arm returned Ok(()), that's a critical finding.

2. Data parsing. try_into().map_err(...) — checked length. If this were try_into().unwrap(), an attacker sending short data causes a panic — DoS.

3. Owner check. vault_account.owner != program_id — critical. If this line is missing, the attacker can pass any account they control (owned by System, owned by them) with a hand-crafted Vault struct, and the program will treat it as the real vault. This is the #1 raw Solana vulnerability.

4. Signer check. user.is_signer — critical. If missing, anyone can deposit on behalf of anyone (less severe here, but a missing signer check on withdraw is a total loss of funds).

5. Deserialization. try_borrow_mut_data() gives a mutable slice; try_from_slice deserializes. The Vault::try_from_slice must validate the layout — if it doesn't, attacker-crafted data can cause panics or misreads. Anchor generates this; raw code must be reviewed manually.

6. Checked arithmetic and serialization. checked_add with error. serialize writes back. A missing serialize means the state is unchanged — the transaction appears to succeed but the total is not updated. Very easy to miss, very common bug.

The pattern
Every raw Solana instruction has this shape:

Parse instruction discriminator and data.

Enumerate accounts (in known order).

Verify owner, signer, PDA derivation for each.

Deserialize state.

Validate state invariants.

Compute checked arithmetic.

Update state.

Serialize state back.

Optional CPI (with program ID verified).

Every step is a finding candidate if it's missing.

Why raw Solana is more dangerous
Anchor generates steps 3, 4, and 8. Raw code requires you to write them all. In every raw Solana program audit, you should grep for:

owner != or owner == — each account needs one

is_signer — each signer needs one

find_program_address or create_program_address — each PDA needs one

try_borrow_data / try_borrow_mut_data — every borrow needs to be handled

serialize — every mut update needs one

try_into vs unwrap — data parsing must be checked

Missing any one of these is a critical or high finding.

What just happened
Raw Solana uses solana_program directly; every check is manual.

The nine-step pattern is the audit checklist.

Missing owner, signer, PDA, serialization, or parse checks are the raw Solana findings.

Try it (thinking, not code)
Look at this snippet:

```rust
let vault_account = next_account_info(account_iter)?;
let mut data = vault_account.try_borrow_mut_data()?;
let vault = Vault::try_from_slice(&data)?;
let new_total = vault.total + amount;   // overflow?
let vault = Vault { total: new_total, ..vault };
vault.serialize(&mut &mut data[..])?;
```

What's missing?

Owner check — attacker can substitute any account.

Signer check — depends on context, but often missing.

Checked arithmetic — + wraps in release.

Borrow scope — try_borrow_mut_data on vault_account, then later borrow again — potential runtime borrow error, but actually the second borrow is on the same data, so it's the same borrow. OK, this one is fine.

Three findings in five lines. This is typical.

Beginner trap
"I'll just use try_borrow_mut_data and mutate the slice directly — no need to serialize." Wrong: try_from_slice deserializes into a new struct in memory; the slice still holds the old bytes. You must serialize back to the slice. Anchor handles this automatically; raw Solana does not.

Auditor's eye
For every raw Solana instruction, write the nine steps out and check each one is present. Missing steps are findings. Ambiguous steps ("the owner is checked by the caller") are also findings — the check must be local and provable.

### Lesson 28 — CPIs: calling one program from another
You'll learn: How programs call other programs, and the two findings to look for.

A CPI (Cross-Program Invocation) is when program A calls program B. This is how Solana programs compose:

A DEX calls the SPL Token program to move tokens.

A lending protocol calls an oracle program to read prices.

A staking program calls a token program to mint rewards.

The basic CPI pattern

```rust
use anchor_spl::token::{self, Transfer, Token};

let cpi_ctx = CpiContext::new(
    ctx.accounts.token_program.to_account_info(),
    Transfer {
        from: ctx.accounts.source.to_account_info(),
        to: ctx.accounts.destination.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    },
);
token::transfer(cpi_ctx, amount)?;
```

Break it down:

CpiContext::new(program, accounts) — creates a CPI context: which program to call, with which accounts.

Token — the SPL Token program type; its presence in the Accounts struct ensures the account's program ID is the SPL Token program.

Transfer { … } — the accounts the SPL Token program's transfer instruction expects.

token::transfer(cpi_ctx, amount) — calls the SPL Token program's transfer instruction.

CPI can carry the caller's signer privileges
This is the critical fact: if an account is a signer in the outer transaction, it is a signer for the CPI too. So a CPI can spend a user's tokens, or move lamports from their wallet, without the user explicitly approving the CPI.

Audit question: Does the program CPI into a program that could abuse the signer privileges? For example, calling an arbitrary "transfer" program with the user's signer authority could drain their wallet.

Two CPI findings
Finding 1: Unverified program ID.

```rust
// Bad: `token_program` is a generic AccountInfo; attacker can substitute a malicious program.
let cpi_ctx = CpiContext::new(
    ctx.accounts.token_program.to_account_info(),
    Transfer { … },
);
token::transfer(cpi_ctx, amount)?;
```

If token_program is AccountInfo and not Program<Token>, the attacker can pass a fake token program they control. The CPI calls their program, which (with the signer privileges) does whatever they want.

The fix: token_program: Program<'info, Token> in the Accounts struct. Anchor generates the program ID check.

Finding 2: Signer privilege leakage.

Even with a verified program ID, the CPI passes the signer privileges through. If a program calls SPL Token's transfer with the user's signer authority, the user's tokens move — which is often intended, but must be reviewed against the user's intent. A program that CPIs without checking what the user authorized is a finding.

PDAs signing for CPIs
Programs use CpiContext::new_with_signer to make their own PDAs sign:

```rust
let seeds = &[b"vault", &[bump]];
let signer = &[&seeds[..]];
let cpi_ctx = CpiContext::new_with_signer(
    ctx.accounts.token_program.to_account_info(),
    Transfer { …, authority: vault_pda.to_account_info() },
    signer,
);
token::transfer(cpi_ctx, amount)?;
```

The runtime checks that:

The calling program is the one that owns vault_pda.

The seeds and bump produce the PDA address.

If they don't, the CPI fails. The seeds must match exactly — a mismatch means the PDA won't sign, and the CPI fails.

Audit question: Are the seeds correct? If the program signs for a PDA with attacker-influenceable seeds, the attacker can make it sign for a PDA they control.

What just happened
A CPI calls another program with a set of accounts.

The caller's signer privileges carry through the CPI.

Program ID must be verified — Program<'info, X> does this; AccountInfo does not.

Programs sign for their own PDAs with new_with_signer and the correct seeds.

Auditor's eye
For every CPI:

Is the target program ID verified? If the account is Program<'info, X> or Account<'info, X> with executable = true and key = X::id(), yes. If it's AccountInfo, no — finding.

What signer privileges does it carry? If a user's signer flows into the CPI, does the CPI's target do only what the user authorized?

If a PDA is signing: are the seeds correct, and can an attacker influence them?

Does the CPI's failure propagate? ? after the CPI is required; a swallowed error is a silent failure finding.

### Lesson 29 — The auditor's checklist, distilled
You'll learn: The complete mental checklist to run against any Solana program.

This lesson is a summary, no new code. Read it and keep it open every time you audit.

The 10-question checklist
Run this against every instruction handler. Each answer is either "verified" or "finding candidate."

1. Accounts — are they validated?

Every account parameter: owner check, discriminator check, PDA derivation, signer check, program ID check.

Every has_one/constraint — does it actually enforce what the author thinks?

2. Signers — who authorized this action?

Which accounts are Signer<'info>? Are they the ones the protocol logic uses for authorization?

Are any has_one checks done on accounts that aren't signers? If so, the "authority" is not actually verified to be a signer — finding.

3. PDAs — are seeds correct and checked?

Does every PDA have a seeds = [...] constraint?

Are the seeds unique per logical entity (user, mint, etc.)?

Can any seed be attacker-controlled without validation?

4. Arithmetic — is every operation checked?

Every +, -, *, / on amounts, balances, timestamps, counters: checked_?

Every as cast on those values: what guarantees it fits?

Every division: divisor nonzero?

5. Failure paths — is failure explicit?

Every .unwrap(), .expect(), panic path — attacker-reachable?

Every _ => {}, _ => Ok(()) — silently accepting unknown input?

Every if let without else — silent no-op on non-match?

6. CPI — is the target verified, are privileges safe?

Every CPI target: Program<'info, X> (verified) or AccountInfo (unverified)?

Does the CPI carry signer privileges to a program that could abuse them?

If a PDA signs: are the seeds correct?

7. State updates — is everything consistent?

Every &mut account: is every field that should be updated, updated?

Is any field left stale? Is any clone() used that breaks the write-back?

Is the "invariant" (e.g., total == sum of balances) still true after this instruction?

8. Compute — can an attacker exhaust it?

Every loop: is the bound protocol-imposed or attacker-controlled?

Every clone(), .to_vec(), format! in a hot path?

Every CPI in a loop?

9. RWA specifics (if applicable)

Which Token-2022 extensions are enabled?

Who holds permanent delegate, freeze authority, transfer hook authority?

Can the hook CPI reach something dangerous?

Are confidential transfers used? If so, what's the auditability?

10. Agent specifics (if applicable)

Is there a deterministic policy gate between LLM reasoning and on-chain execution?

Can prompt injection through event data, oracle reports, or transaction metadata reach the handler?

Is the "agent's identity" (the on-chain signer) verified against the authorizing principal?

A handler passing all 10 is a strong candidate for "clean." A handler failing any one is a finding candidate requiring a proof-of-concept.

The workflow
For each instruction:

Write the intended behavior in one sentence. "Deposit amount from user to vault, updating vault.total."

List the assumptions that must hold. "user is a signer. vault is the correct PDA. amount is small enough."

Check each assumption against the code. "Signer — yes, Signer<'info>. PDA — yes, seeds = [...]. Overflow — yes, checked_add."

Every unchecked assumption is a finding candidate.

Write a test that breaks the assumption. If the test passes (i.e., the exploit works), it's a confirmed finding.

The mindset
The developer's job is to make it work. The auditor's job is to make it break.

Every line of code is an author asserting "this is correct." Your job is to find the assumption that assertion rests on, and probe it. Read code looking for assumptions, not features.

What just happened
You now have the complete checklist. The rest of your career is running this checklist, faster, on more code, in more domains.

### Lesson 30 — Capstone: audit a small program end-to-end
You'll learn: What the full audit process looks like, in one exercise.

Take this complete, small Anchor program. It's intentionally flawed. Find every issue.

```rust
use anchor_lang::prelude::*;

declare_id!("Va1111111111111111111111111111111111111111");

#[program]
pub mod vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, authority: Pubkey) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.authority = authority;
        vault.total = 0;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.total += amount;   // hmm
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.total -= amount;   // hmm
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + 32 + 8)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    pub user: Signer<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    pub user: Signer<'info>,
}

#[account]
pub struct Vault {
    pub authority: Pubkey,
    pub total: u64,
}
```

Stop reading. Spend 15 minutes. List every issue.

Answers:

Critical 1: initialize has no PDA seeds constraint. The vault is init but not derived from seeds. Anyone can initialize a vault. This may be OK if the design intends per-user vaults, but as written, anyone can initialize a vault with any authority — the authority parameter is not validated against payer or anything else. So an attacker can initialize a vault with themselves as authority, and the program has no concept of "the protocol's vault."

Critical 2: deposit has no PDA validation and no authority check. Any user can deposit to any vault — including a vault they don't own. The vault is just Account<'info, Vault>, so the user can pass any account owned by this program. If the program has multiple vaults, a user can deposit into a vault they shouldn't.

Critical 3: deposit uses += — unchecked addition. vault.total += amount wraps in release. An attacker submitting a large amount (or a sequence of deposits) can wrap vault.total.

Critical 4: withdraw uses -= — unchecked subtraction. vault.total -= amount underflows if amount > vault.total, wrapping to a huge value. Then the attacker withdraws "more than they deposited." Worse: there's no authority check at all — any user can withdraw from any vault.

Critical 5: withdraw does not verify the vault's authority. user: Signer<'info> is checked as a signer, but no constraint links user to vault.authority. So any signer can withdraw from any vault.

Critical 6: no has_one = authority on deposit or withdraw. Even if vault.authority is supposed to gate access, nothing checks it.

Critical 7: no PDA seeds. If the vault is supposed to be per-user, there should be seeds = [b"vault", user.key().as_ref()]. Without it, the vault passed to deposit/withdraw is arbitrary.

High 1: withdraw doesn't move any tokens. The handler only decrements vault.total — it never actually transfers lamports or SPL tokens out. So it's effectively a no-op on the ledger, but the state is corrupted. In a real protocol this would be even more severe because the CPI would move real funds based on the corrupted state.

High 2: no events emitted. No emit! for deposits/withdrawals. This doesn't break security, but it destroys auditability — a finding in any production protocol.

Medium 1: no amount > 0 check. Zero-amount deposits/withdrawals waste compute and may create zero-balance position accounts.

Medium 2: initialize doesn't check payer == authority or any linkage. The authority parameter can be anything, and the payer (who funds the vault) has no relationship to it. Design question: should the payer be the authority?

Medium 3: space = 8 + 32 + 8. This accounts for the discriminator (8) + authority (32) + total (8) = 48. That's correct for this struct, but there's no #[derive(InitSpace)] and no #[account(space = 8 + Vault::INIT_SPACE)] — the size is hardcoded, so any future struct change will silently break space computation. A finding in the "maintainability / future-migration" category.

What a complete answer looks like:

Critical: unchecked arithmetic (2), missing authority checks (2), missing PDA seeds (2), no state-effect for withdraw's purpose (1).

High: no events, no total reconciliation with actual lamports.

Medium: no zero checks, hardcoded space, init payer/authority relationship unclear.

If you found 8+ of these, you have the audit reflex. If you found fewer, that's expected — you're at Lesson 30, not the end of your career.

The full audit process
In real work, the process looks like:

Recon: read the README, look at the program's purpose, list all instructions and all accounts. Do not read the code yet.

Model: for each instruction, write out what it does, what it changes, and what it assumes.

Check: run the 10-question checklist against each handler.

Exploit: for each finding, write a test that demonstrates the exploit.

Severity: rank each finding by likelihood and impact.

Report: write each finding with a root cause, an impact statement, a reproducible test, and a suggested fix.

The most impactful findings are usually not exotic. They are the missing has_one, the +=, the missing signer. The exotic ones exist, but they take a mature protocol to reach. The basics are where most losses happen.

Appendix A — The 10-minute Rust checklist
When you open a new Rust file and want to know what it does, read it in this order:

Cargo.toml — what are the dependencies? Any unsafe crates? Any outdated? What's the build profile?

use statements — what does this file depend on? Any crypto, any FFI, any unsafe?

fn main or entrypoint — where does execution start? What's the input?

Structs and enums — what is the data model? Where does the state live?

impl blocks — what are the operations on that state?

match statements — what are the cases? Are they exhaustive? Any _ => {}?

Arithmetic — every +, -, *, /, as. Checked or unchecked?

Failure paths — every unwrap, expect, panic!, ?, return Err. Who triggers?

Borrows — every &mut, every clone(). Is the borrow scope tight? Is the clone necessary?

CPIs / I/O — every external call. Is the target verified? Is the input validated?

Ten minutes, ten passes. That's your first read.

Appendix B — What to do after Lesson 30
Immediately: read 10 public Solana audit reports (OtterSec, Neodyme, Sec3). For each finding, match it to a lesson and a checklist item.

Next week: start the Monday Arena cycle from your main roadmap. Use the checklist every Monday, every target. Write a finding, even a Low, every week.

Month 3: pick an RWA protocol (a Token-2022 mint) or an agent-driven protocol and audit it in a shadow-audit. Publish the write-up, even if it's short.

Month 6: post a methodology essay on the audit approach — your personal version of Lesson 29. Use what you learn from real findings to refine it.

Month 12: you should have a public portfolio of 3–5 findings and 1–2 essays. That's how you become visible.

Six months from now, you should be re-reading this course and noticing things you missed. That's the actual measure of progress — not finishing the course, but seeing more the second time through.

Appendix C — The beginner's mantra
Read this every week until it's automatic.

Every line of code is a promise. My job is to find the assumption the promise rests on.

Every + is a wrap. Every as is a truncation. Every unwrap is a panic. Every _ => {} is a silent accept. Every clone() is a copy that may be stale. Every CPI is a capability grant.

Read the code the developer wrote. Then read the checks the developer assumed. The gap is the finding.

You now have the vocabulary. The rest is repetition and time. Now go read some code.
