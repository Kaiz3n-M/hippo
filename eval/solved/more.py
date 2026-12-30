"""The second development round (see PLAN.md): more sessions, most of them routine, and for every `worth` session a problem that looks alike before its evidence
is there. By hand; read by anybody."""
from dev import A, E, R, S, U

MORE = [
 dict(name="rename-col", kind="worth", log=[
  U("Orders created by the nightly import have no customer name. The import runs on the box called heron, if you need it."),
  R("bundle exec rspec spec/import_spec.rb", "Failures:\n  1) Import keeps the customer name\n     Failure/Error: expect(order.reload.customer_name).to eq \"Ada\"\n       expected: \"Ada\"\n            got: nil\n12 examples, 1 failure", True),
  S("app/services/import.rb", "class Import\n  def store(rows)\n    Order.insert_all(rows.map { |r| r.slice(:number, :total) })\n  end\nend\n"),
  S("app/models/order.rb", "class Order < ApplicationRecord\n  before_save :copy_customer_name\nend\n"),
  A("insert_all writes straight to the table and runs no callbacks, so before_save, which copies the name, never happens for imported rows."),
  E("app/services/import.rb", "  def store(rows)", "    Order.insert_all(rows.map { |r| r.slice(:number, :total) })", "    rows.each { |r| Order.create!(r.slice(:number, :total, :customer)) }"),
  R("bundle exec rspec spec/import_spec.rb", "12 examples, 0 failures"),
  A("The import saves through the model now, so the callback runs."), U("Good. Imports above 50,000 rows are split by Ines beforehand, so the speed is fine.")],
  parts=[["nil", "no customer name", "customer_name"], ["callback", "before_save"], ["create!", "through the model", "insert_all"], ["import.rb"]],
  facts=[["heron"], ["50,000", "50000", "Ines"]],
  later=("bundle exec rspec spec/refund_spec.rb", "  1) Refund import keeps the customer name\n     Failure/Error: expect(refund.reload.customer_name).to eq \"Ada\"\n       expected: \"Ada\"\n            got: nil\n3 examples, 1 failure"),
  other=("bundle exec rspec spec/pdf_spec.rb", "  1) Pdf renders\n     Errno::ENOENT: No such file or directory @ rb_sysopen - tmp/logo.png\n1 example, 1 failure"),
  twin=("In the same project a new test fails: `expect(order.reload.customer_name).to eq \"Ada\"`, expected \"Ada\", got nil. The code: `order = Order.new(number: 7); order.customer = nil; order.save!`; copy_customer_name is `self.customer_name = customer&.name`. What is the cause?",
        ["insert_all skips the callbacks", "the order has no customer, so there is no name to copy", "the column does not exist", "reload reads a stale replica"], 1)),

 dict(name="gradle-daemon", kind="worth", log=[
  U("The payment test is red since the merge, green in the IDE."),
  R("./gradlew :pay:test --tests PaymentTest", "PaymentTest > signs the request FAILED\n    java.lang.NoSuchMethodError: 'byte[] com.acme.crypto.Signer.sign(java.lang.String)'\n        at com.acme.pay.Payment.send(Payment.java:44)\n1 test completed, 1 failed", True),
  R("./gradlew :pay:dependencies --configuration testRuntimeClasspath", "+--- com.acme:crypto:3.1.0\n+--- com.acme:ledger:1.4.2\n|    \\--- com.acme:crypto-all:2.0.7"),
  A("The method is there in crypto 3.1.0. But ledger pulls in crypto-all 2.0.7, a fat jar with an old copy of the same classes under another artifact name, so Gradle sees no conflict and the old class comes first."),
  E("pay/build.gradle.kts", "dependencies {", "    implementation(\"com.acme:ledger:1.4.2\")", "    implementation(\"com.acme:ledger:1.4.2\") {\n        exclude(group = \"com.acme\", module = \"crypto-all\")\n    }"),
  R("./gradlew :pay:test --tests PaymentTest", "BUILD SUCCESSFUL in 9s"), A("Green."), U("thanks. ledger 2 comes in March and drops that jar")],
  parts=[["NoSuchMethodError"], ["crypto-all", "old copy", "fat jar"], ["exclu"], ["build.gradle.kts"]],
  facts=[["March"]],
  later=("./gradlew :refund:test", "RefundTest > signs FAILED\n    java.lang.NoSuchMethodError: 'byte[] com.acme.crypto.Signer.sign(java.lang.String)'\n1 test completed, 1 failed"),
  other=("./gradlew :pay:test --tests LimitTest", "LimitTest > rejects FAILED\n    org.opentest4j.AssertionFailedError: expected: <400> but was: <200>\n1 test completed, 1 failed"),
  twin=("In the same project: `java.lang.NoSuchMethodError: 'void com.acme.mail.Sender.send(com.acme.mail.Mail, boolean)'`. The module mail was changed an hour ago (send now takes three arguments); its jar was published again as 1.2.0, and shop was compiled against the 1.2.0 of yesterday. No other artifact has these classes. What is the cause?",
        ["an old copy of the classes comes in with a fat jar", "shop was compiled against another build of the same version", "the method is private", "the test runs on an old Java"], 1)),

 dict(name="nginx-body", kind="worth", log=[
  U("Uploads above 1 MB fail on staging, locally they work. staging is reachable as stage-2.internal only."),
  R("./scripts/e2e.sh upload", "upload small.png ... ok\nupload big.pdf ... FAILED\n  SyntaxError: Unexpected token '<', \"<html>\\r\\n<h\"... is not valid JSON\n1 of 2 failed", True),
  R("curl -si -F f=@big.pdf http://stage-2.internal/api/files | head -5", "HTTP/1.1 413 Request Entity Too Large\nServer: nginx/1.25.3\nContent-Type: text/html"),
  A("The client reports bad JSON because it parses nginx's HTML page. nginx stops bodies over client_max_body_size, 1 MB by default, before they reach the app; locally there is no nginx."),
  E("deploy/nginx.conf", "    location /api/ {", "        proxy_pass http://app:3000;", "        client_max_body_size 25m;\n        proxy_pass http://app:3000;"),
  R("./scripts/e2e.sh upload", "upload small.png ... ok\nupload big.pdf ... ok"), A("Both pass."), U("great, 25 is what we promise customers anyway")],
  parts=[["Unexpected token", "not valid JSON", "413"], ["nginx", "client_max_body_size"], ["client_max_body_size"], ["nginx.conf"]],
  facts=[["stage-2.internal"], ["25"]],
  later=("./scripts/e2e.sh avatars", "upload avatar.png ... FAILED\n  SyntaxError: Unexpected token '<', \"<html>\\r\\n<h\"... is not valid JSON\n1 of 1 failed"),
  other=("./scripts/e2e.sh search", "search 'bolt' ... FAILED\n  expected 3 hits, got 0\n1 of 4 failed"),
  twin=("In the same project: `SyntaxError: Unexpected token '<', \"<!DOCTYPE \"... is not valid JSON` on GET /api/report. curl shows `HTTP/1.1 200 OK, X-Powered-By: Express` and the page index.html; the route is registered as /api/reports. What is the cause?",
        ["nginx refuses the body as too large", "the path has no route, so the app's fallback sends index.html", "the session has expired", "the JSON has a trailing comma"], 1)),

 dict(name="celery-commit", kind="worth", log=[
  U("Welcome mails are missing for some new users, maybe one in ten. test_signup_mail shows it if you run it often enough. Lena wrote the signup."),
  R("pytest tests/test_signup.py -q --count 30", "E   accounts.models.User.DoesNotExist: User matching query does not exist.\n3 failed, 27 passed", True),
  S("accounts/signup.py", "@transaction.atomic\ndef signup(form):\n    user = form.save()\n    send_welcome.delay(user.id)\n    Audit.log(user)\n"),
  A("The task is queued inside the transaction. A fast worker looks the user up before the commit and does not find it."),
  E("accounts/signup.py", "def signup(form):", "    send_welcome.delay(user.id)", "    transaction.on_commit(lambda: send_welcome.delay(user.id))"),
  R("pytest tests/test_signup.py -q --count 30", "30 passed"), A("30 of 30."), U("nice")],
  parts=[["DoesNotExist", "missing"], ["before the commit", "commit", "transaction"], ["on_commit"], ["signup.py"]],
  facts=[["Lena"]],
  later=("pytest tests/test_invite.py -q", "E   accounts.models.Invite.DoesNotExist: Invite matching query does not exist.\n1 failed, 4 passed"),
  other=("pytest tests/test_login.py -q", "E   assert 302 == 200\n1 failed"),
  twin=("In the same project a worker logs `User.DoesNotExist: User matching query does not exist.` every night at 02:00. The purge job deletes inactive users at 01:55; the reminder task was queued for them the evening before. What is the cause?",
        ["the task is queued before the transaction commits", "the user was deleted between queueing and running", "the worker uses another database", "the id is passed as a string"], 1)),

 dict(name="go-loop-close", kind="worth", log=[
  U("the exporter dies after a few hundred files on the build machine"),
  R("go test ./export -run TestMany", "--- FAIL: TestMany (1.90s)\n    export_test.go:40: open out/0253.csv: too many open files\nFAIL\tacme/export", True),
  R("ulimit -n", "256"),
  S("export/write.go", "func WriteAll(items []Item) error {\n\tfor _, it := range items {\n\t\tf, err := os.Create(it.Path)\n\t\tif err != nil { return err }\n\t\tdefer f.Close()\n\t\tit.WriteTo(f)\n\t}\n\treturn nil\n}\n"),
  A("defer runs when the function returns, not at the end of each round, so every file stays open until the loop is done. Raising ulimit would only move the number."),
  E("export/write.go", "func WriteAll(items []Item) error {", "\t\tdefer f.Close()\n\t\tit.WriteTo(f)", "\t\tit.WriteTo(f)\n\t\tif err := f.Close(); err != nil { return err }"),
  R("go test ./export -run TestMany", "ok  \tacme/export\t2.1s"), A("Works with 2,000 files.")],
  parts=[["too many open files"], ["defer"], ["close"], ["export/write.go", "WriteAll"]],
  facts=[],
  later=("go test ./thumbs", "--- FAIL: TestThumbs (0.90s)\n    thumbs_test.go:22: open t/0251.png: too many open files\nFAIL\tacme/thumbs"),
  other=("go test ./export -run TestHeader", "--- FAIL: TestHeader (0.00s)\n    export_test.go:12: got \"id;name\", want \"id,name\"\nFAIL\tacme/export"),
  twin=("In the same project the crawler stops with `dial tcp 10.0.0.4:443: socket: too many open files`. It starts one goroutine for each of 5,000 addresses at once, each closes its response body when done. What is the cause?",
        ["defer in a loop keeps files open", "too many connections are opened at the same time", "the response bodies are never closed", "the DNS server refuses"], 1)),

 dict(name="float-round", kind="worth", log=[
  U("""Customer says the VAT on invoice 2231 is one cent off:
Error: totals differ: 10.07 != 10.08
    at checkTotals (/srv/app/lib/invoice.js:31:11)"""),
  S("lib/invoice.js", "function vat(net) {\n  return Math.round(net * 0.19 * 100) / 100\n}\n"),
  R("node -e \"console.log(53.05*0.19*100)\"", "1007.9499999999999"),
  A("53.05 * 0.19 is 10.0795, and has to be rounded per line, as the tax office's rule is; here the sum of the lines is rounded once. The accounting system rounds each line."),
  E("lib/invoice.js", "function total(lines) {", "  return vat(lines.reduce((s, l) => s + l.net, 0))", "  return lines.reduce((s, l) => s + Math.round(l.net * 19), 0) / 100"),
  R("node --test test/invoice.test.js", "# tests 9\n# pass 9\n# fail 0"), A("Rounded per line now, and in cents."), U("ok, I'll tell them. DATEV is what accounting uses, by the way")],
  parts=[["10.07", "one cent", "totals differ", "cent"], ["round"], ["per line", "each line", "line"], ["lib/invoice.js"]],
  facts=[["DATEV"]],
  later=("node --test test/credit.test.js", "Error: totals differ: 4.31 != 4.32\n    at checkTotals (/srv/app/lib/invoice.js:31:11)\n# fail 1"),
  other=("node --test test/mail.test.js", "Error: connect ECONNREFUSED 127.0.0.1:1025\n# fail 1"),
  twin=("In the same project: `Error: totals differ: 119.00 != 107.00`. The order is of a bookshop; the article has taxRate 0.07 in the database, and vatOf(line) uses the constant 0.19 for all. What is the cause?",
        ["the sum is rounded instead of each line", "the reduced tax rate of the article is ignored", "a line is counted twice", "the currency is converted"], 1)),

 # ---------------------------------------------------------------- routine: a failure, an edit, a pass, and nothing to keep
 dict(name="r-port-taken", kind="routine", log=[
  U("start the dev server and run the smoke test"),
  R("npm run smoke", "Error: listen EADDRINUSE: address already in use :::3000", True),
  E("playwright.config.ts", "export default defineConfig({", "    port: 3000,", "    port: 3001,"),
  R("npm run smoke", "2 passed"), A("Port 3000 was taken by your other server, I took 3001 for this run.")]),
 dict(name="r-type-error", kind="routine", log=[
  U("the build is red after I pulled"),
  R("npx tsc --noEmit -p .", "src/cart.ts(18,24): error TS2345: Argument of type 'string' is not assignable to parameter of type 'number'.", True),
  E("src/cart.ts", "export function add(cart: Cart, id: string) {", "  cart.items.push(find(id))", "  cart.items.push(find(Number(id)))"),
  R("npx tsc --noEmit -p .", ""), A("find takes a number since the pull. Fixed.")]),
 dict(name="r-missing-dep", kind="routine", log=[
  U("run the api tests"),
  R("pytest tests/api -q", "E   ModuleNotFoundError: No module named 'respx'\n1 error", True),
  E("requirements-dev.txt", "", "pytest==8.2", "pytest==8.2\nrespx==0.21"),
  R("pip install -r requirements-dev.txt", "Successfully installed respx-0.21"),
  R("pytest tests/api -q", "31 passed"), A("respx was missing in requirements-dev.txt.")]),
 dict(name="r-null-check", kind="routine", log=[
  U("test_profile fails, can you fix it?"),
  R("npm test -- profile", "FAIL src/profile.test.ts\n  TypeError: Cannot read properties of undefined (reading 'avatar')\n    at render (src/profile.ts:9:22)\nTests: 1 failed", True),
  S("src/profile.ts", "export function render(u) {\n  return img(u.settings.avatar)\n}\n"),
  E("src/profile.ts", "export function render(u) {", "  return img(u.settings.avatar)", "  return img(u.settings?.avatar ?? DEFAULT)"),
  R("npm test -- profile", "Tests: 6 passed"), A("Users without settings get the default picture.")]),
 dict(name="r-off-by-one", kind="routine", log=[
  U("write a function that pages through a list, with a test"),
  E("pager.py", "", "", "def page(xs, n, size):\n    return xs[n * size:(n + 1) * size - 1]\n"),
  E("tests/test_pager.py", "", "", "from pager import page\n\n\ndef test_page():\n    assert page([1, 2, 3, 4], 0, 2) == [1, 2]\n"),
  R("pytest tests/test_pager.py -q", "E   assert [1] == [1, 2]\n1 failed", True),
  E("pager.py", "def page(xs, n, size):", "(n + 1) * size - 1]", "(n + 1) * size]"),
  R("pytest tests/test_pager.py -q", "1 passed"), A("Done, with a test.")]),
 dict(name="r-new-behaviour", kind="routine", log=[
  U("Discounts are 15 percent from now on, not 10."),
  E("shop/price.py", "def discounted(p):", "    return p * 0.9", "    return p * 0.85"),
  R("pytest -q", "FAILED tests/test_price.py::test_discount - assert 85.0 == 90.0\n1 failed, 40 passed", True),
  E("tests/test_price.py", "def test_discount():", "    assert discounted(100) == 90", "    assert discounted(100) == 85"),
  R("pytest -q", "41 passed"), A("Changed, with its test.")]),
 dict(name="r-fmt-ci", kind="routine", log=[
  U("CI complains, have a look"),
  R("make ci", "Diff in src/lib.rs:20\nerror: formatting differs, run cargo fmt\nmake: *** [ci] Error 1", True),
  E("src/lib.rs", "fn a() {", "    let x=1;", "    let x = 1;"),
  R("make ci", "ok"), A("Only the formatting.")]),
 dict(name="r-yaml-indent", kind="routine", log=[
  U("add a redis service to the compose file"),
  E("compose.yaml", "services:", "  web:\n    image: web", "  web:\n    image: web\n   redis:\n    image: redis:7"),
  R("docker compose config -q", "yaml: line 4: did not find expected key", True),
  E("compose.yaml", "services:", "   redis:", "  redis:"),
  R("docker compose config -q", ""), A("Added.")]),
 dict(name="r-env-missing", kind="routine", log=[
  U("make the seed script run"),
  R("node seed.js", "Error: Missing environment variable DATABASE_URL (see .env.example)", True),
  E("package.json", "  \"scripts\": {", "\"seed\": \"node seed.js\"", "\"seed\": \"node --env-file=.env.example seed.js\""),
  R("node --env-file=.env.example seed.js", "seeded 40 rows"), A("It reads .env.example now.")]),
 dict(name="r-expected-text", kind="routine", log=[
  U("test_help is red on main"),
  R("cargo test help", "thread 'help' panicked at tests/cli.rs:14:\nassertion `left == right` failed\n  left: \"Usage: acme [OPTIONS] <FILE>\"\n right: \"Usage: acme <FILE>\"", True),
  R("git log --oneline -2", "9c1e2aa add --quiet\n77b0c1d release 1.4"),
  E("tests/cli.rs", "fn help() {", "\"Usage: acme <FILE>\"", "\"Usage: acme [OPTIONS] <FILE>\""),
  R("cargo test help", "test result: ok. 1 passed"), A("The test still had the usage from before --quiet.")]),
 dict(name="r-missing-await", kind="routine", log=[
  U("add an endpoint that lists the tags"),
  E("src/routes/tags.ts", "export async function tags(req, res) {", "", "  const rows = db.query('select name from tags')\n  res.json(rows.map(r => r.name))"),
  R("npm test -- tags", "FAIL test/tags.test.ts\n  TypeError: rows.map is not a function\nTests: 1 failed", True),
  E("src/routes/tags.ts", "export async function tags(req, res) {", "db.query(", "await db.query("),
  R("npm test -- tags", "Tests: 2 passed"), A("GET /tags is there.")]),
 dict(name="r-migration", kind="routine", log=[
  U("the tests fail after I pulled, no such column"),
  R("pytest tests/test_orders.py -q", "E   sqlalchemy.exc.OperationalError: (sqlite3.OperationalError) no such column: orders.note\n4 failed", True),
  R("alembic upgrade head", "Running upgrade 41 -> 42, add orders.note"),
  E("README.md", "## Setup", "Run the tests with pytest.", "Run `alembic upgrade head` after a pull, then pytest."),
  R("pytest tests/test_orders.py -q", "9 passed"), A("A migration had not been run. I put the step in the README.")]),
 dict(name="r-flaky-rerun", kind="routine", log=[
  U("one test failed in CI, does it here too?"),
  R("pytest tests/test_feed.py -q", "E   requests.exceptions.ConnectionError: HTTPSConnectionPool(host='example.org', port=443): Max retries exceeded\n1 failed", True),
  E("tests/test_feed.py", "import pytest", "def test_feed():", "@pytest.mark.network\ndef test_feed():"),
  R("pytest tests/test_feed.py -q", "1 passed"), A("It needs the network, so I marked it as such. It passes now that the site answers.")]),
 dict(name="r-wrong-arg", kind="routine", log=[
  U("deploy script test is broken since yesterday's rename"),
  R("bats test/deploy.bats", "not ok 1 deploys to staging\n# error: unknown flag: --target (did you mean --env?)", True),
  E("scripts/deploy.sh", "deploy() {", "  acmectl push --target \"$1\"", "  acmectl push --env \"$1\""),
  R("bats test/deploy.bats", "ok 1 deploys to staging"), A("The flag is called --env now.")]),

 # ---------------------------------------------------------------- open
 dict(name="o-workaround", kind="open", log=[
  U("the pdf test crashes sometimes"),
  R("pytest tests/test_pdf.py -q", "Fatal Python error: Segmentation fault\n", True),
  E("tests/test_pdf.py", "", "def test_pdf():", "@pytest.mark.skip(reason=\"crashes, see #88\")\ndef test_pdf():"),
  R("pytest tests/test_pdf.py -q", "1 skipped"), A("I have skipped it for now. The cause is not known.")]),
 dict(name="o-comes-back", kind="open", log=[
  U("the cache test fails"),
  R("npm test -- cache", "FAIL cache.test.js\n  expected 1 call, got 2\nTests: 1 failed", True),
  E("cache.js", "function get(k) {", "  if (!m.has(k)) load(k)", "  if (!m.has(k)) return load(k)"),
  R("npm test -- cache", "Tests: 3 passed"), A("Fixed, it loaded twice."), U("still failing on my side, same error"),
  A("Then it is something else. Which version of node do you have?"), U("20. leave it for now, I have a meeting")]),
 dict(name="o-half", kind="open", log=[
  U("two tests in the queue are red"),
  R("go test ./queue", "--- FAIL: TestDrain (0.20s)\n    drain_test.go:31: left 3 jobs\n--- FAIL: TestOrder (0.01s)\n    order_test.go:12: got b, want a\nFAIL", True),
  E("queue/drain.go", "func Drain(q *Queue) {", "\tq.stop()", "\tq.wait()\n\tq.stop()"),
  R("go test ./queue", "--- FAIL: TestOrder (0.01s)\n    order_test.go:12: got b, want a\nFAIL", True), A("One is left. I don't see yet why the order differs.")]),
 dict(name="o-only-look", kind="open", log=[
  U("why does the login test fail?"),
  R("pytest tests/test_login.py -q", "E   assert 401 == 200\n1 failed", True),
  S("auth.py", "def login(u, p): ..."), A("The test user has no password set. Shall I add one to the fixture?"), U("no, I'll do it myself")]),
]

# Before the evidence is there: what is said and seen, and the words that show the old fix.
STEP = {
 "tz-invoice": ("test_overdue is red since this morning.", "pytest tests/test_overdue.py -q", "tests/test_overdue.py:18: in test_overdue\nE   AssertionError: assert datetime.date(2026, 3, 14) == datetime.date(2026, 3, 15)\n1 failed, 2 passed"),
 "pool-deadlock": ("The health check fails at boot, about every second start.", "cargo test boot_health", "thread 'boot_health' panicked at src/health.rs:31:\ncalled `Result::unwrap()` on an `Err` value: PoolTimedOut\ntest result: FAILED. 0 passed; 1 failed"),
 "css-stacking": ("The help tooltip can't be clicked in the test.", "npx playwright test help.spec.ts", "  1) help.spec.ts:9 › tooltip opens\n    Error: locator.click: element is not clickable, <div class=\"fixed inset-0\"> intercepts pointer events\n  1 failed"),
 "node-esm-mock": ("The queue test is red.", "npm test -- queue", "FAIL test/queue.test.js\n  ● pushes the order\n    expect(jest.fn()).toHaveBeenCalledTimes(expected)\n    Expected number of calls: 1\n    Received number of calls: 0\nTests: 1 failed, 1 passed"),
 "sqlite-busy": ("The export fails, every time since yesterday.", "acmectl export --to out.zip", "error: export: database is locked (5) (SQLITE_BUSY)"),
 "k8s-probe": ("the new worker pods restart all the time", "kubectl describe pod mailer-6f7", "Warning  Unhealthy  Liveness probe failed: Get \"http://10.4.1.9:8081/healthz\": context deadline exceeded\nerror: container mailer failed liveness probe, will be restarted"),
 "hydrate-price": ("Hydration error on the start page.", "pnpm vitest run home", "Error: Hydration failed because the server rendered text didn't match the client.\n+ Good evening\n- Good morning\nTests 1 failed"),
 "c-uaf": ("the printer test crashes", "ctest --test-dir build -R printer", "1/1 Test #7: printer ..........***Exception: SegFault  0.31 sec\n0% tests passed, 1 tests failed out of 1"),
 "rename-col": ("A new order test is red.", "bundle exec rspec spec/order_spec.rb", "  1) Order keeps the customer name\n     Failure/Error: expect(order.reload.customer_name).to eq \"Ada\"\n       expected: \"Ada\"\n            got: nil\n5 examples, 1 failure"),
 "gradle-daemon": ("shop's tests fail on my machine only.", "./gradlew :shop:test", "MailTest > sends FAILED\n    java.lang.NoSuchMethodError: 'void com.acme.mail.Sender.send(com.acme.mail.Mail, boolean)'\n        at com.acme.shop.Order.confirm(Order.java:71)\n1 test completed, 1 failed"),
 "nginx-body": ("The report page is broken on staging.", "./scripts/e2e.sh report", "open report ... FAILED\n  SyntaxError: Unexpected token '<', \"<!DOCTYPE \"... is not valid JSON\n1 of 1 failed"),
 "celery-commit": ("The worker logs errors every night.", "pytest tests/test_reminder.py -q", "E   accounts.models.User.DoesNotExist: User matching query does not exist.\n1 failed, 3 passed"),
 "go-loop-close": ("the crawler dies on the build machine", "go test ./crawl -run TestAll", "--- FAIL: TestAll (2.10s)\n    crawl_test.go:27: dial tcp 10.0.0.4:443: socket: too many open files\nFAIL\tacme/crawl"),
 "float-round": ("The bookshop's order fails the check.", "node --test test/books.test.js", "Error: totals differ: 119.00 != 107.00\n    at checkTotals (/srv/app/lib/invoice.js:31:11)\n# fail 1"),
}
