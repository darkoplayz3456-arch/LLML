// tests/integration.rs — end-to-end tests: run LLML source and check output
use llml::run_source;

const STACK: usize = 64 * 1024 * 1024;

fn run_big(src: &str) -> Result<String, String> {
    let owned = src.to_string();
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || run_source(&owned))
        .unwrap()
        .join()
        .unwrap_or_else(|e| std::panic::resume_unwind(e))
}

fn out(src: &str) -> String {
    match run_big(src) {
        Ok(s) => s,
        Err(e) => panic!("program failed:\n{}\n--- error: {}", src, e),
    }
}

fn err(src: &str) -> String {
    match run_big(src) {
        Ok(s) => panic!("expected an error, got output:\n{}", s),
        Err(e) => e,
    }
}

fn say(src: &str) -> String {
    let s = out(src);
    s.trim_end_matches('\n').to_string()
}

// ---------- literals & operators ----------

#[test]
fn arithmetic() {
    assert_eq!(say("say 2 plus 3 times 4"), "14");
    assert_eq!(say("say (2 plus 3) times 4"), "20");
    assert_eq!(say("say 7 divided by 2"), "3.5");
    assert_eq!(say("say 7 mod 3"), "1");
    assert_eq!(say("say -5 plus 2"), "-3");
}

#[test]
fn english_operators() {
    assert_eq!(say("say 10 is greater than 5"), "true");
    assert_eq!(say("say 10 is at least 10"), "true");
    assert_eq!(say("say 10 is at most 9"), "false");
    assert_eq!(say("say \"abc\" is less than \"abd\""), "true");
    assert_eq!(say("say 3 is 3.0"), "true");
    assert_eq!(say("say 3 is not 4"), "true");
    assert_eq!(say("say not true"), "false");
    assert_eq!(say("say true and not false"), "true");
    assert_eq!(say("say true or false and false"), "true");
}

#[test]
fn short_circuit_logic() {
    // the right side must not be evaluated when the left decides
    out("set calls to 0
define bump:
    set calls to calls plus 1
    give true
end function
if false and bump() then
    say \"no\"
end if
if true or bump() then
    say \"yes\"
end if
say calls");
    assert_eq!(out("set calls to 0
define bump:
    set calls to calls plus 1
    give true
end function
if false and bump() then
    say \"no\"
end if
if true or bump() then
    say \"yes\"
end if
say calls"), "yes\n0\n");
}

#[test]
fn string_semantics() {
    assert_eq!(say("say \"ab\" plus \"cd\" plus 12"), "abcd12");
    assert_eq!(say("say \"ha\" times 3"), "hahaha");
    assert_eq!(say("say \"cat\" in \"concatenate\""), "true");
    assert_eq!(say("say \"hello\" is \"hello\""), "true");
    assert_eq!(say("say len(\"héllo\")"), "5");
    assert_eq!(say("say \"hello\"[1]"), "e");
    assert_eq!(say("say slice(\"hello\", 1, 4)"), "ell");
}

#[test]
fn truthiness_and_types() {
    assert_eq!(say("if 0 then say \"t\" otherwise say \"f\" end if"), "f");
    assert_eq!(say("if \"\" then say \"t\" otherwise say \"f\" end if"), "f");
    assert_eq!(say("if [] then say \"t\" otherwise say \"f\" end if"), "f");
    assert_eq!(say("if [1] then say \"t\" otherwise say \"f\" end if"), "t");
    assert_eq!(say("say 1 is a number and \"x\" is a string and nothing is nothing"), "true");
    assert_eq!(say("say [] is a list and {} is a map"), "true");
    assert_eq!(say("say math.sqrt is a function"), "true");
}

// ---------- variables & control flow ----------

#[test]
fn variables_and_scoping() {
    assert_eq!(say("set x to 5\nincrease x by 3\ndecrease x by 1\nsay x"), "7");
    assert_eq!(out("set x to 5
define f:
    set x to 100
    give x
end function
say f()
say x"), "100\n5\n");
}

#[test]
fn if_chain() {
    let src = "set n to 42
if n is less than 10 then
    say \"small\"
else if n is less than 100 then
    say \"medium\"
otherwise
    say \"large\"
end if";
    assert_eq!(say(src), "medium");
}

#[test]
fn loops() {
    assert_eq!(say("repeat 3 times\n    say \"hi\"\nend repeat"), "hi\nhi\nhi");
    assert_eq!(say("repeat with i from 1 to 5 step 2\n    say i\nend repeat"), "1\n3\n5");
    assert_eq!(say("repeat with i from 5 to 1\n    say i\nend repeat"), "5\n4\n3\n2\n1");
    assert_eq!(say("set total to 0\nrepeat with v in [1, 2, 3, 4]\n    increase total by v\nend repeat\nsay total"), "10");
    assert_eq!(say("set i to 0\nrepeat while i is less than 3\n    say i\n    increase i by 1\nend repeat"), "0\n1\n2");
}

#[test]
fn break_and_continue() {
    assert_eq!(out("repeat with i from 1 to 10
    if i is 4 then
        break
    end if
    say i
end repeat"), "1\n2\n3\n");
    assert_eq!(out("repeat with i from 1 to 6
    if i mod 2 is 0 then
        continue
    end if
    say i
end repeat"), "1\n3\n5\n");
}

#[test]
fn break_outside_loop_is_parse_error() {
    let e = err("break");
    assert!(e.contains("'break'"), "unexpected message: {}", e);
}

#[test]
fn functions_and_recursion() {
    assert_eq!(say("define add with a and b:\n    give a plus b\nend function\nsay add(2, 40)"), "42");
    assert_eq!(out("define fact with n:
    if n is at most 1 then
        give 1
    end if
    give n times fact(n minus 1)
end function
say fact(10)"), "3628800\n");
    // multiple arguments, default-free
    let e = err("define f with a:\n    give a\nend function\nf(1, 2)");
    assert!(e.contains("expects 1 argument"), "unexpected message: {}", e);
}

#[test]
fn recursion_limit() {
    let e = err("define f with n:\n    give f(n)\nend function\nf(1)");
    assert!(e.contains("recursion"), "unexpected message: {}", e);
}

#[test]
fn attempt_recover() {
    assert_eq!(say("attempt\n    say 1 divided by 0\nrecover as err\n    say \"caught: \" plus err\nend attempt"), "caught: division by zero");
    assert_eq!(say("attempt\n    raise \"boom\"\nrecover as err\n    say err\nend attempt"), "boom");
    // uncaught raises propagate
    let e = err("raise \"kaboom\"");
    assert!(e.contains("kaboom"), "unexpected message: {}", e);
}

// ---------- collections ----------

#[test]
fn lists() {
    assert_eq!(say("set l to [3, 1, 2]\nsay sort(l)\nsay sort(l, true)\nsay max(l)\nsay sum(l)\nsay l[0]"), "[1, 2, 3]\n[3, 2, 1]\n3\n6\n3");
    assert_eq!(say("set l to []\npush(l, 1)\npush(l, 2, 3)\nsay l\nsay pop(l)\nsay len(l)"), "[1, 2, 3]\n3\n2");
    assert_eq!(say("set l to [1, 2, 3]\nset l[1] to 99\nsay l\nsay l[-1]"), "[1, 99, 3]\n3");
    assert_eq!(say("say reverse([1, 2, 3])\nsay reverse(\"abc\")"), "[3, 2, 1]\ncba");
    assert_eq!(say("say join([\"a\", \"b\", \"c\"], \"-\")\nsay split(\"a,b,c\", \",\")"), "a-b-c\n[\"a\", \"b\", \"c\"]");
    assert_eq!(say("say [1, 2] plus [3]\nsay [1, 2, 3] contains 2\nsay 2 in [1, 2, 3]"), "[1, 2, 3]\ntrue\ntrue");
    assert_eq!(say("say range(4)\nsay range(1, 4)\nsay range(1, 9, 3)"), "[0, 1, 2, 3]\n[1, 2, 3, 4]\n[1, 4, 7]");
}

#[test]
fn maps() {
    assert_eq!(say("set m to {\"a\": 1, \"b\": 2}\nsay m[\"a\"]\nsay m.a\nsay keys(m)\nsay values(m)\nsay has(m, \"b\")"), "1\n1\n[\"a\", \"b\"]\n[1, 2]\ntrue");
    assert_eq!(say("set m to {}\nset m.name to \"llml\"\nset m[\"year\"] to 2026\nsay m\nsay delete(m, \"year\")\nsay m"), "{name: llml, year: 2026}\ntrue\n{name: llml}");
    let e = err("set m to {\"a\": 1}\nsay m[\"z\"]");
    assert!(e.contains("no key 'z'"), "unexpected message: {}", e);
}

// ---------- builtins ----------

#[test]
fn builtin_functions() {
    assert_eq!(say("say type(1)\nsay type(\"x\")\nsay type([])\nsay type({})\nsay type(nothing)"), "number\nstring\nlist\nmap\nnothing");
    assert_eq!(say("say num(\"3.5\") plus 1\nsay int(3.9)\nsay round(2.567, 2)\nsay abs(-4)\nsay floor(-2.1)\nsay ceil(-2.9)"), "4.5\n3\n2.57\n4\n-3\n-2");
    assert_eq!(say("say min(3, 1, 2)\nsay max([4, 9, 2])\nsay char(97)\nsay code(\"a\")"), "1\n9\na\n97");
    assert_eq!(say("say find(\"hello world\", \"world\")\nsay find(\"abc\", \"z\")\nsay find([10, 20], 20)"), "6\n-1\n1");
    assert_eq!(say("assert(1 is 1)\nsay \"ok\""), "ok");
    let e = err("assert(false, \"mismatch\")");
    assert!(e.contains("mismatch"), "unexpected message: {}", e);
}

#[test]
fn unknown_variable_message() {
    let e = err("say valu");
    assert!(e.contains("unknown variable 'valu'"), "unexpected message: {}", e);
}

#[test]
fn helpful_assignment_hint() {
    let e = err("x = 5");
    assert!(e.contains("this line has no effect"), "unexpected message: {}", e);
    let e2 = err("set x = 5");
    assert!(e2.contains("set x to value"), "unexpected message: {}", e2);
}

// ---------- stdlib modules ----------

#[test]
fn math_module() {
    assert_eq!(say("say math.sqrt(144)\nsay math.pow(2, 10)\nsay round(math.pi, 4)\nsay math.sigmoid(0)\nsay math.softmax([1, 2, 3])"), "12\n1024\n3.1416\n0.5\n[0.09003057317038046, 0.24472847105479764, 0.6652409557748218]");
    assert_eq!(say("say math.mean([1, 2, 3, 4])\nsay math.median([1, 9, 5])\nsay math.dot([1, 2], [3, 4])\nsay math.clamp(99, 0, 10)"), "2.5\n5\n11\n10");
    let e = err("say math.sqrt(-1)");
    assert!(e.contains("square root"), "unexpected message: {}", e);
    let e2 = err("say math.nope()");
    assert!(e2.contains("has no function 'nope'"), "unexpected message: {}", e2);
}

#[test]
fn strings_module() {
    assert_eq!(say("say strings.upper(\"hi\")\nsay strings.title_case(\"hello big world\")\nsay strings.pad_left(\"7\", 3)"), "HI\nHello Big World\n  7");
    assert_eq!(say("say strings.format(\"{} has {} items\", \"cart\", 3)"), "cart has 3 items");
    assert_eq!(say("say strings.words(\"Hello, world!\")"), "[\"Hello\", \",\", \"world\", \"!\"]");
    assert_eq!(say("say strings.starts_with(\"llml\", \"ll\")\nsay strings.ends_with(\"llml\", \"ml\")"), "true\ntrue");
}

#[test]
fn random_module() {
    assert_eq!(say("random.seed(42)\nsay random.integer(1, 100)\nrandom.seed(42)\nsay random.integer(1, 100)"), "15\n15");
    assert_eq!(say("random.seed(7)\nsay random.choice([\"a\", \"b\", \"c\"])"), "c");
    assert_eq!(say("set s to random.shuffle([1, 2, 3, 4, 5])\nsay len(s)\nsay sum(s)"), "5\n15");
    assert_eq!(say("random.seed(1)\nsay random.sample([1, 2, 3, 4, 5], 3)"), "[3, 1, 5]");
    assert_eq!(say("set p to random.probability()\nsay p is at least 0 and p is at most 1"), "true");
}

#[test]
fn json_module() {
    assert_eq!(say("set v to json.parse(\"{\\\"a\\\": [1, 2], \\\"b\\\": true}\")\nsay v.a[1]\nsay v.b\nsay json.stringify(v)"), "2\ntrue\n{\"a\": [1, 2], \"b\": true}");
    assert_eq!(say("say json.stringify({\"x\": nothing, \"y\": 2.5})"), "{\"x\": null, \"y\": 2.5}");
    assert_eq!(say("say json.parse(\"[10, 20, 30]\")[2]"), "30");
    let e = err("json.parse(\"{bad}\")");
    assert!(e.contains("invalid JSON"), "unexpected message: {}", e);
}

#[test]
fn json_save_load_roundtrip() {
    let dir = std::env::temp_dir().join("llml_test_json");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.json");
    let ps = path.to_str().unwrap().replace('\\', "/");
    let src = format!(
        "json.save({{\"model\": \"tiny\", \"acc\": 0.93, \"tags\": [\"a\", \"b\"]}}, \"{}\")\nset v to json.load(\"{}\")\nsay v.acc\nsay v.tags[0]",
        ps, ps
    );
    assert_eq!(say(&src), "0.93\na");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn tensor_module() {
    assert_eq!(say("set t to tensor.zeros([2, 3])\nsay tensor.shape(t)\nsay tensor.size(t)\nsay t"), "[2, 3]\n6\n[[0, 0, 0], [0, 0, 0]]");
    assert_eq!(say("set a to tensor.from([[1, 2], [3, 4]])\nset b to tensor.transpose(a)\nsay tensor.tolist(b)\nsay tensor.matmul(a, b)"), "[[1, 3], [2, 4]]\n[[5, 11], [11, 25]]");
    assert_eq!(say("say tensor.add(tensor.ones([2]), tensor.ones([2]))\nsay tensor.scale(tensor.from([1, 2]), 5)"), "[2, 2]\n[5, 10]");
    assert_eq!(say("say tensor.mean(tensor.from([1, 2, 3, 4]))\nsay tensor.argmax(tensor.from([4, 9, 2]))\nsay tensor.norm(tensor.from([3, 4]))"), "2.5\n1\n5");
}

#[test]
fn tensor_module_reshapes() {
    assert_eq!(say("set t to tensor.from([1, 2, 3, 4])\nsay tensor.tolist(tensor.reshape(t, [2, 2]))\nsay tensor.tolist(tensor.row(tensor.from([[1, 2], [3, 4]]), 1))\nsay tensor.flatten(tensor.from([[1], [2]]))"), "[[1, 2], [3, 4]]\n[3, 4]\n[1, 2]");
    assert_eq!(say("say tensor.describe(tensor.ones([2, 2])).mean"), "1");
    let e = err("tensor.matmul(tensor.ones([2, 3]), tensor.ones([2, 3]))");
    assert!(e.contains("inner dimensions"), "unexpected message: {}", e);
}

#[test]
fn tokens_module() {
    let src = "set vocab to tokens.train_vocab(\"the cat sat on the mat the end\", 6)\nsay vocab\nset ids to tokens.encode(\"the cat\", vocab)\nsay ids\nsay tokens.decode(ids, vocab)";
    assert_eq!(say(src), "{<unk>: 0, the: 1, cat: 2, end: 3, mat: 4, on: 5}\n[1, 2]\nthe cat");
    assert_eq!(say("say tokens.characters(\"ab\")\nsay tokens.words(\"hi there\")"), "[\"a\", \"b\"]\n[\"hi\", \"there\"]");
}

#[test]
fn model_module_linear() {
    let src = "set m to model.create(\"fit\", {type: \"linear\"})\nmodel.train(m, {xs: [1, 2, 3, 4], ys: [2.1, 3.9, 6.2, 7.8]})\nsay round(model.predict(m, 5), 1)\nsay round(model.info(m).slope, 2)\nsay round(model.info(m).r2, 3)";
    assert_eq!(say(src), "9.8\n1.94\n0.996");
}

#[test]
fn model_module_tiny_lm() {
    let src = "set m to model.create(\"tiny\")\nmodel.train(m, [\"the cat sat\", \"the dog ran\", \"the cat ran\"])\nsay model.generate(m, \"the\", 4)\nsay model.info(m).trained";
    // generation must be deterministic and non-empty
    let o = out(src);
    assert!(o.starts_with("the "), "unexpected generation: {}", o);
}

#[test]
fn model_save_load() {
    let dir = std::env::temp_dir().join("llml_test_model");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("m.json");
    let ps = path.to_str().unwrap().replace('\\', "/");
    let src = format!(
        "set m to model.create(\"save-test\", {{type: \"linear\"}})\nmodel.train(m, {{xs: [1, 2, 3], ys: [2, 4, 6]}})\nmodel.save(m, \"{}\")\nset m2 to model.load(\"{}\")\nsay round(model.predict(m2, 10), 1)\nsay model.info(m2).slope",
        ps, ps
    );
    assert_eq!(say(&src), "20\n2");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn data_module_csv() {
    let dir = std::env::temp_dir().join("llml_test_data");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.csv");
    let ps = path.to_str().unwrap().replace('\\', "/");
    let src = format!(
        "data.save_csv([{{name: \"ada\", score: 99}}, {{name: \"grace, g\", score: 88}}], \"{}\")\nset rows to data.load_csv(\"{}\")\nsay rows[0].name\nsay rows[1].name\nsay data.summarize([1, 2, 3, 4]).mean\nsay len(data.head(rows, 1))",
        ps, ps
    );
    assert_eq!(say(&src), "ada\ngrace, g\n2.5\n1");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn data_module_text_files() {
    let dir = std::env::temp_dir().join("llml_test_text");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.txt");
    let ps = path.to_str().unwrap().replace('\\', "/");
    let src = format!(
        "data.save_text(\"line one\\nline two\\n\", \"{}\")\nsay len(data.load_lines(\"{}\"))\ndata.append_text(\"line three\\n\", \"{}\")\nsay len(data.load_lines(\"{}\"))",
        ps, ps, ps, ps
    );
    assert_eq!(say(&src), "2\n3");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn time_module() {
    assert_eq!(say("set t to time.now()\nsay t.year is at least 2026\nsay len(t.weekday) is greater than 5\nsay type(time.unix())"), "true\ntrue\nnumber");
    assert_eq!(say("say time.iso(0)"), "1970-01-01 00:00:00");
    assert_eq!(say("say time.iso(1730740000)"), "2024-11-04 17:06:40");
}

#[test]
fn use_statement() {
    assert_eq!(say("use math, strings\nsay strings.upper(\"ok\")"), "OK");
    let e = err("use nope");
    assert!(e.contains("unknown module 'nope'"), "unexpected message: {}", e);
}

#[test]
fn stop_exits_early() {
    assert_eq!(out("say 1\nstop\nsay 2"), "1\n");
}

#[test]
fn comments() {
    assert_eq!(say("# hash comment\nsay 1 # trailing\nnote a plain-English comment\nsay 2"), "1\n2");
}

#[test]
fn multiline_expressions_ok() {
    assert_eq!(say("set x to 1 plus\n2\nsay x"), "3");
}

// ---------- examples run end-to-end ----------

#[test]
fn all_examples_run() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let dir = std::path::Path::new(manifest).join("examples");
    let mut found = 0;
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .expect("examples directory")
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("llm") {
            found += 1;
            let src = std::fs::read_to_string(&path).unwrap();
            let src2 = src.clone();
            if let Err(e) = std::thread::Builder::new()
                .stack_size(STACK)
                .spawn(move || run_source(&src2))
                .unwrap()
                .join()
                .unwrap_or_else(|e| std::panic::resume_unwind(e))
            {
                panic!("example {} failed: {}", path.display(), e);
            }
        }
    }
    assert!(found >= 10, "expected at least 10 examples, found {}", found);
}
