//! What well-known developer tools *are*, so "which package manager do I
//! use?" finds "User prefers pnpm over npm".
//!
//! A question often names a category while the memory names only the tool,
//! and neither the embeddings nor the reranker reliably know that pnpm is a
//! package manager. LongMemEval's authors close that gap by having an LLM
//! write extra facts for every memory; hippo appends a sentence from this
//! static table instead ("pnpm is a JavaScript package manager that installs
//! packages and dependencies, like yarn and bun."). The hint is indexed,
//! embedded and shown to the reranker, never displayed. Categories are
//! written as the predicate of that sentence, in the words a question uses.

/// Bump when the table changes: stored embeddings carry it and are rebuilt.
pub const VERSION: u32 = 4;

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[rustfmt::skip]
const TABLE: &[(&str, &[&str])] = &[
    ("a JavaScript package manager that installs packages and dependencies", &["npm", "pnpm", "yarn", "bun"]),
    ("a Python package manager for dependencies and virtualenvs", &["pip", "pipx", "poetry", "uv", "conda", "pipenv", "hatch", "pdm", "pip-tools", "micromamba", "mamba", "virtualenv"]),
    ("a package manager that installs dependencies and software", &["cargo", "maven", "gradle", "composer", "bundler", "nuget", "homebrew", "brew", "apt", "go modules", "vcpkg", "conan", "cocoapods", "carthage", "swift package manager", "opam", "cabal", "leiningen", "sbt", "nix", "chocolatey", "winget", "pacman", "dnf", "flatpak"]),
    ("a code editor or IDE, a text editor for writing code", &["vim", "neovim", "nvim", "emacs", "helix", "vscode", "vs code", "visual studio code", "intellij", "webstorm", "pycharm", "goland", "rustrover", "zed", "sublime text", "xcode", "android studio", "cursor", "geany", "notepad++", "textmate", "bbedit", "lapce", "clion", "phpstorm", "datagrip", "visual studio", "eclipse", "netbeans", "spacemacs", "doom emacs", "lazyvim", "astronvim", "nano"]),
    ("a hosting platform where the app is deployed, hosted and served", &["fly.io", "vercel", "netlify", "heroku", "render", "railway", "cloudflare pages", "github pages", "digitalocean", "linode", "hetzner", "app engine", "elastic beanstalk", "azure app service", "deno deploy", "koyeb", "northflank", "coolify", "dokku", "caprover", "platform.sh", "pythonanywhere", "replit", "glitch", "firebase hosting", "aws amplify", "amplify", "kinsta", "wp engine", "zeabur", "ovh", "ovhcloud", "scaleway", "vultr", "upcloud"]),
    ("a cloud provider for infrastructure", &["aws", "gcp", "google cloud", "azure", "cloudflare", "oracle cloud", "oci", "ibm cloud", "alibaba cloud", "scaleway", "ovhcloud", "hetzner cloud", "vultr"]),
    ("a serverless functions platform for compute", &["lambda", "cloud functions", "cloudflare workers", "cloud run", "fargate", "azure functions", "vercel functions", "netlify functions", "aws lambda", "openfaas", "knative"]),
    ("a container orchestration platform that deploys and runs clusters", &["kubernetes", "k8s", "helm", "nomad", "docker swarm", "ecs", "eks", "gke", "aks", "openshift", "k3s", "k3d", "minikube", "microk8s", "rancher", "kustomize"]),
    ("a container tool that builds and runs images", &["docker", "podman", "docker compose", "containerd", "buildah", "kaniko", "buildkit", "devcontainer", "dev containers", "lxc", "lxd", "apptainer"]),
    ("an infrastructure as code tool for provisioning", &["terraform", "pulumi", "cloudformation", "ansible", "cdk", "opentofu", "chef", "puppet", "crossplane", "terragrunt", "bicep", "serverless framework", "sst", "aws sam", "saltstack"]),
    ("a CI service, continuous integration where builds, the pipeline and tests run", &["github actions", "gitlab ci", "circleci", "jenkins", "travis", "buildkite", "teamcity", "azure pipelines", "bitbucket pipelines", "drone", "woodpecker", "concourse", "semaphore", "codebuild", "codepipeline", "cloud build", "bitrise", "codemagic", "appveyor", "tekton", "jenkins x", "gocd", "travis ci", "circle ci", "gitea actions", "forgejo actions", "xcode cloud"]),
    ("a relational SQL database", &["postgres", "postgresql", "mysql", "mariadb", "sqlite", "sql server", "oracle", "cockroachdb", "aurora", "planetscale", "neon", "supabase", "mssql", "tidb", "yugabytedb", "singlestore", "vitess", "turso", "libsql", "d1", "alloydb", "cockroach", "db2", "h2", "percona"]),
    ("a NoSQL database, a document store", &["mongodb", "mongo", "dynamodb", "couchdb", "firestore", "cassandra", "cosmos db", "couchbase", "ravendb", "faunadb", "scylladb", "scylla", "hbase", "bigtable", "documentdb", "pocketbase", "surrealdb", "rethinkdb"]),
    ("a cache, an in-memory key-value store for caching", &["redis", "memcached", "valkey", "keydb", "dragonfly", "hazelcast", "varnish", "ehcache"]),
    ("a search engine for full-text search, autocomplete and search-as-you-type", &["elasticsearch", "opensearch", "meilisearch", "typesense", "algolia", "solr", "manticore", "quickwit", "tantivy", "lucene", "orama", "pagefind", "bleve"]),
    ("a vector database that stores embeddings", &["pinecone", "weaviate", "qdrant", "milvus", "chroma", "pgvector", "lancedb", "vespa", "turbopuffer", "faiss", "annoy", "hnswlib", "zilliz", "marqo"]),
    ("a data warehouse, an analytics database where SQL queries run", &["snowflake", "bigquery", "redshift", "databricks", "clickhouse", "duckdb", "synapse", "firebolt", "starrocks", "druid", "pinot", "trino", "presto", "dremio", "motherduck", "teradata", "vertica", "greenplum"]),
    ("a message queue and event streaming platform for background jobs", &["kafka", "rabbitmq", "sqs", "sns", "pubsub", "nats", "kinesis", "celery", "sidekiq", "bullmq", "temporal", "activemq", "zeromq", "redpanda", "pulsar", "service bus", "azure service bus", "event hubs", "nsq", "beanstalkd", "resque", "rq", "dramatiq", "inngest", "trigger.dev", "hatchet", "faktory", "oban", "good job", "solid queue", "delayed job", "graphile worker", "pg-boss", "amazon mq"]),
    ("an ORM, an object-relational mapper for database access", &["prisma", "drizzle", "typeorm", "sequelize", "sqlalchemy", "django orm", "activerecord", "hibernate", "diesel", "sqlx", "gorm", "entity framework", "kysely", "mikro-orm", "peewee", "tortoise orm", "sqlmodel", "pony orm", "ecto", "sea-orm", "seaorm", "jooq", "mybatis", "dapper", "ef core", "eloquent", "mongoose", "ent", "sqlc", "sqlboiler", "core data"]),
    ("an error tracking service where exceptions and crash reports show up", &["sentry", "rollbar", "bugsnag", "honeybadger", "raygun", "airbrake", "glitchtip", "highlight.io", "crashlytics", "firebase crashlytics", "logrocket", "trackjs", "instabug", "appsignal"]),
    ("a monitoring and observability tool for metrics, dashboards and alerts", &["datadog", "grafana", "prometheus", "new relic", "honeycomb", "dynatrace", "splunk", "cloudwatch", "opentelemetry", "elastic apm", "zabbix", "nagios", "icinga", "netdata", "victoriametrics", "thanos", "mimir", "signoz", "appdynamics", "instana", "chronosphere", "coralogix", "sumo logic", "axiom", "groundcover", "pyroscope", "parca", "scout apm", "skylight"]),
    ("a logging service that aggregates and stores logs", &["loki", "papertrail", "logtail", "better stack", "logz.io", "fluentd", "logstash", "graylog", "sumo logic", "mezmo", "logdna", "loggly", "seq", "fluent bit", "elk stack", "kibana", "cloud logging", "stackdriver", "axiom"]),
    ("an on-call tool for incident paging and alerts", &["pagerduty", "opsgenie", "incident.io", "victorops", "rootly", "firehydrant", "grafana oncall", "splunk on-call", "xmatters", "squadcast"]),
    ("a payments provider for card payments, billing and checkout", &["stripe", "paypal", "adyen", "braintree", "paddle", "square", "lemon squeezy", "chargebee", "recurly", "mollie", "klarna", "razorpay", "checkout.com", "worldpay", "gocardless", "authorize.net", "apple pay", "google pay", "stripe billing", "revenuecat", "lago", "zuora", "chargify", "fastspring", "mercado pago", "paystack", "flutterwave", "coinbase commerce"]),
    ("an authentication provider for login, sign-in, identity and SSO", &["auth0", "okta", "clerk", "cognito", "keycloak", "firebase auth", "supabase auth", "workos", "nextauth", "auth.js", "passport", "supertokens", "stytch", "descope", "frontegg", "fusionauth", "authelia", "authentik", "ory", "ory kratos", "zitadel", "azure ad", "entra id", "microsoft entra", "better-auth", "better auth", "devise", "omniauth", "django-allauth", "passport.js", "magic.link", "kinde", "hanko", "dex", "oauth2-proxy"]),
    ("an email service for sending transactional email", &["sendgrid", "mailgun", "postmark", "ses", "resend", "mailchimp", "sparkpost", "amazon ses", "brevo", "sendinblue", "mailjet", "mandrill", "loops", "customer.io", "convertkit", "mailtrap", "mailersend", "plunk", "react email", "mjml"]),
    ("an SMS and messaging API for texts and phone calls", &["twilio", "vonage", "messagebird", "plivo", "sinch", "telnyx", "bandwidth", "nexmo", "textmagic"]),
    ("a feature flag service for experiments and rollouts", &["launchdarkly", "unleash", "flagsmith", "growthbook", "split.io", "statsig", "configcat", "optimizely", "devcycle", "flipper", "flipt", "go feature flag", "featurevisor", "eppo", "abtasty", "vwo"]),
    ("a product analytics tool that tracks events and user behaviour", &["mixpanel", "amplitude", "segment", "posthog", "heap", "google analytics", "plausible", "fathom", "umami", "matomo", "pirsch", "simple analytics", "rudderstack", "pendo", "fullstory", "hotjar", "microsoft clarity", "smartlook", "kissmetrics", "countly", "snowplow", "jitsu", "openpanel"]),
    ("object storage or a CDN for files and uploads", &["s3", "r2", "gcs", "azure blob", "backblaze", "minio", "cloudinary", "uploadthing", "cloudfront", "fastly", "akamai", "bunny.net", "bunnycdn", "keycdn", "azure cdn", "wasabi", "digitalocean spaces", "storj", "tigris", "cloudflare images", "imagekit", "vercel blob", "filestack", "uploadcare", "transloadit", "seaweedfs", "ceph", "b2"]),
    ("a secrets manager for credentials and environment variables", &["vault", "1password", "doppler", "infisical", "aws secrets manager", "sops", "dotenv", "aws ssm", "parameter store", "ssm parameter store", "azure key vault", "key vault", "google secret manager", "secret manager", "sealed secrets", "external secrets", "akeyless", "conjur", "envkey", "dotenvx", "berglas", "git-secret"]),
    ("a version control and code hosting service for repositories and pull requests", &["github", "gitlab", "bitbucket", "gitea", "git", "sourcehut", "codeberg", "forgejo", "gerrit", "phabricator", "perforce", "mercurial", "hg", "svn", "subversion", "jujutsu", "jj", "sapling", "azure repos", "codecommit", "radicle", "gitee"]),
    ("an issue tracker for project management, tickets and tasks", &["jira", "linear", "asana", "trello", "clickup", "shortcut", "notion", "youtrack", "github issues", "github projects", "taiga", "redmine", "bugzilla", "pivotal tracker", "monday.com", "zenhub", "wrike", "smartsheet", "huly", "airtable"]),
    ("a team chat app for messaging and communication", &["slack", "discord", "microsoft teams", "mattermost", "zulip", "rocket.chat", "google chat", "webex", "chanty"]),
    ("a documentation site generator for docs", &["docusaurus", "mkdocs", "sphinx", "gitbook", "mintlify", "readme.io", "storybook", "vitepress", "vuepress", "docsify", "nextra", "starlight", "antora", "redoc", "swagger ui", "readthedocs", "jsdoc", "typedoc", "rustdoc", "javadoc", "doxygen", "pdoc", "mdbook", "read the docs"]),
    ("a testing framework, a test runner for unit tests and specs", &["jest", "vitest", "mocha", "pytest", "unittest", "rspec", "junit", "go test", "xunit", "phpunit", "jasmine", "karma", "qunit", "minitest", "testng", "spock", "kotest", "nunit", "mstest", "catch2", "googletest", "gtest", "doctest", "nextest", "cargo-nextest", "cargo test", "codeception", "behat", "cucumber", "robot framework", "ginkgo", "gomega", "exunit", "pester", "xctest", "testing library", "react testing library", "chai", "nose2", "tox", "nox"]),
    ("an end-to-end testing tool that tests the app in a real browser", &["playwright", "cypress", "selenium", "puppeteer", "webdriverio", "testcafe", "nightwatch", "detox", "appium", "maestro", "katalon", "browserstack", "sauce labs", "lambdatest", "testim", "mabl"]),
    ("a linter for static analysis, lint checks and code style", &["eslint", "biome", "ruff", "flake8", "pylint", "mypy", "clippy", "golangci-lint", "rubocop", "stylelint", "sonarqube", "oxlint", "tslint", "jshint", "xo", "pyflakes", "pycodestyle", "shellcheck", "hadolint", "markdownlint", "yamllint", "ktlint", "detekt", "swiftlint", "checkstyle", "pmd", "spotbugs", "errorprone", "staticcheck", "credo", "phpstan", "php codesniffer", "cppcheck", "clang-tidy", "commitlint", "actionlint", "tflint", "megalinter", "deepsource", "codacy", "codeclimate", "code climate", "sonarcloud"]),
    ("a code formatter that formats code automatically", &["prettier", "black", "rustfmt", "gofmt", "isort", "dprint", "gofumpt", "yapf", "autopep8", "clang-format", "ktfmt", "swiftformat", "google-java-format", "spotless", "php-cs-fixer", "standardrb", "taplo", "shfmt", "sqlfluff", "stylua", "oxfmt"]),
    ("a bundler, a build tool that bundles and compiles code", &["webpack", "vite", "esbuild", "rollup", "parcel", "turbopack", "tsup", "swc", "babel", "turborepo", "nx", "bazel", "make", "cmake", "rspack", "rolldown", "snowpack", "browserify", "gulp", "grunt", "metro", "microbundle", "unbuild", "pkgroll", "lerna", "moonrepo", "buck2", "msbuild", "ninja", "meson", "scons", "xmake", "autotools"]),
    ("a frontend framework, a UI library for building interfaces", &["react", "vue", "angular", "svelte", "solid", "preact", "htmx", "alpine.js", "lit", "qwik", "stencil", "ember", "ember.js", "backbone.js", "mithril", "elm", "solid.js", "solidjs", "hotwire", "livewire", "blazor", "leptos", "yew", "dioxus", "sycamore", "jquery"]),
    ("a web framework, a full-stack or meta-framework for building web apps", &["next.js", "nextjs", "nuxt", "sveltekit", "remix", "astro", "gatsby", "rails", "ruby on rails", "django", "flask", "fastapi", "express", "nestjs", "laravel", "spring boot", "phoenix", "axum", "actix", "gin", "hono", "koa", "fastify", "hapi", "adonisjs", "sails", "meteor", "redwoodjs", "create-t3-app", "solidstart", "qwik city", "vike", "elysia", "litestar", "starlette", "sanic", "tornado", "pyramid", "falcon", "quart", "django rest framework", "drf", "django ninja", "sinatra", "hanami", "roda", "symfony", "codeigniter", "cakephp", "yii", "asp.net", "asp.net core", "micronaut", "quarkus", "dropwizard", "vert.x", "ktor", "javalin", "play framework", "spring", "spring mvc", "struts", "beego", "revel", "salvo", "yesod", "drogon"]),
    ("a CSS framework for styling", &["tailwind", "tailwindcss", "bootstrap", "sass", "styled-components", "emotion", "chakra ui", "material ui", "mui", "shadcn", "unocss", "windi css", "stylus", "postcss", "bulma", "pico css", "pico.css", "open props", "vanilla-extract", "stitches", "panda css", "linaria", "css modules", "tachyons", "semantic ui", "styled-jsx"]),
    ("a state management library for app state", &["redux", "zustand", "mobx", "pinia", "recoil", "jotai", "xstate", "valtio", "nanostores", "effector", "ngrx", "vuex", "redux toolkit", "mobx-state-tree", "legend-state", "preact signals", "tanstack store"]),
    ("an API style or data fetching library", &["graphql", "rest", "grpc", "trpc", "apollo", "react query", "tanstack query", "swr", "openapi", "json-rpc", "soap", "odata", "falcor", "urql", "graphql-request", "connectrpc", "twirp", "thrift", "rtk query", "orpc", "ts-rest", "hasura", "postgraphile", "graphql yoga", "apollo server", "mercurius", "type-graphql", "graphene", "ariadne", "gqlgen", "async-graphql", "swagger", "asyncapi", "raml"]),
    ("a programming language", &["rust", "python", "typescript", "javascript", "golang", "java", "kotlin", "swift", "ruby", "php", "elixir", "scala", "c#", "c++", "haskell", "zig", "clojure", "erlang", "ocaml", "f#", "dart", "lua", "perl", "julia", "nim", "fortran", "cobol", "objective-c", "groovy", "matlab", "solidity", "racket", "common lisp", "lisp", "prolog", "webassembly", "wasm", "visual basic", "vb.net", "delphi", "purescript", "rescript", "coffeescript", "smalltalk"]),
    ("a JavaScript runtime", &["node", "node.js", "nodejs", "deno", "bun", "workerd", "llrt", "quickjs", "v8"]),
    ("a shell or terminal emulator for the command line", &["zsh", "bash", "fish", "powershell", "iterm", "iterm2", "warp", "wezterm", "alacritty", "kitty", "ghostty", "tmux", "nushell", "xonsh", "elvish", "ksh", "tcsh", "cmd", "windows terminal", "konsole", "gnome terminal", "termius", "zellij", "byobu"]),
    ("an operating system, an OS", &["macos", "linux", "ubuntu", "debian", "fedora", "arch linux", "windows", "wsl", "nixos", "freebsd", "openbsd", "netbsd", "centos", "rhel", "red hat", "rocky linux", "almalinux", "alpine", "alpine linux", "linux mint", "pop os", "manjaro", "endeavouros", "opensuse", "suse", "gentoo", "void linux", "elementary os", "chromeos", "ios", "ipados", "android", "watchos", "raspberry pi os", "raspbian", "kali", "qubes", "asahi linux", "sonoma", "sequoia", "ventura", "big sur", "windows 11", "windows 10"]),
    ("an AI coding assistant, an LLM", &["claude", "claude code", "copilot", "github copilot", "chatgpt", "codex", "gemini", "aider", "windsurf", "cody", "tabnine", "codeium", "cline", "roo code", "amazon q", "codewhisperer", "devin", "replit agent", "bolt.new", "v0", "lovable", "jetbrains ai", "junie", "gemini cli", "opencode", "zed ai", "supermaven", "perplexity", "deepseek", "llama", "qwen", "grok", "gpt-4", "gpt-4o", "gpt-5", "o3", "sonnet", "haiku"]),
    ("a design tool for mockups", &["figma", "sketch", "penpot", "framer", "adobe xd", "invision", "zeplin", "balsamiq", "axure", "photoshop", "affinity designer", "canva", "protopie", "uizard", "whimsical", "lunacy"]),
    ("a mobile app framework", &["react native", "flutter", "expo", "swiftui", "jetpack compose", "ionic", "capacitor", "kotlin multiplatform", "kmp", "compose multiplatform", "xamarin", "maui", "nativescript", "cordova", "phonegap"]),
    ("a data pipeline orchestrator, a workflow scheduler for ETL jobs", &["airflow", "dagster", "prefect", "dbt", "luigi", "argo workflows", "fivetran", "airbyte", "kestra", "flyte", "metaflow", "kedro", "argo", "oozie", "azkaban", "nifi", "apache nifi", "step functions", "aws step functions", "data factory", "azure data factory", "aws glue", "dataform", "sqlmesh"]),
    ("a dataframe library for tabular data processing and analysis", &["pandas", "polars", "spark", "pyspark", "dask", "numpy", "arrow", "vaex", "modin", "cudf", "datafusion", "ibis", "pyarrow", "data.table", "dplyr", "tidyverse", "xarray", "daft", "duckdb"]),
    ("a machine learning framework for training models", &["pytorch", "tensorflow", "jax", "scikit-learn", "sklearn", "hugging face", "transformers", "keras", "xgboost", "lightgbm", "catboost", "onnx", "onnxruntime", "tensorrt", "mlx", "paddlepaddle", "fastai", "pytorch lightning", "flax", "optax", "mxnet", "caffe", "theano", "sentence-transformers", "tinygrad", "ggml", "llama.cpp"]),
    ("a notebook for data exploration", &["jupyter", "colab", "observable", "hex", "marimo", "jupyterlab", "jupyter notebook", "deepnote", "nteract", "quarto", "rmarkdown", "r markdown", "livebook", "polynote", "kaggle"]),
    ("an API testing tool, an HTTP client", &["postman", "insomnia", "bruno", "httpie", "curl", "hoppscotch", "rapidapi", "thunder client", "rest client", "httpyac", "hurl", "xh", "grpcurl", "newman", "wget"]),
    ("a reverse proxy, web server and load balancer", &["nginx", "caddy", "traefik", "haproxy", "envoy", "apache", "openresty", "iis", "lighttpd", "elb", "alb", "nlb", "application load balancer", "cloud load balancing", "pingora", "nginx proxy manager"]),
    ("a DNS provider and domain registrar", &["route53", "route 53", "namecheap", "gandi", "cloudflare dns", "godaddy", "porkbun", "hover", "dnsimple", "name.com", "google domains", "squarespace domains", "cloudflare registrar", "ns1"]),
    ("a runtime version manager that switches Node or Python versions", &["mise", "asdf", "nvm", "fnm", "volta", "pyenv", "rbenv", "rustup", "sdkman", "goenv", "chruby", "rvm", "jenv", "nodenv", "tfenv", "tfswitch", "gvm", "fvm", "juliaup", "ghcup"]),
    ("a local container runtime, a Docker Desktop alternative that runs containers on a laptop", &["orbstack", "colima", "rancher desktop", "docker desktop", "lima", "podman desktop"]),
    ("a container registry that stores images", &["ecr", "gcr", "artifact registry", "docker hub", "ghcr", "quay", "harbor", "jfrog", "artifactory", "sonatype nexus", "azure container registry", "acr", "gitlab registry", "github packages", "verdaccio", "cloudsmith", "packagecloud", "gemfury", "codeartifact", "zot"]),
    ("a command-line argument parser for CLI flags", &["clap", "structopt", "argh", "click", "typer", "argparse", "commander", "yargs", "cobra", "urfave cli", "picocli", "oclif", "citty", "cac", "meow", "minimist", "docopt", "python-fire", "cyclopts", "kingpin", "pflag", "thor", "optparse", "getopt", "clikt", "swift-argument-parser", "bpaf", "pico-args", "lexopt"]),
    ("a serialization library for serializing and deserializing JSON and config files", &["serde", "serde json", "pydantic", "marshmallow", "zod", "yup", "valibot", "protobuf", "jackson", "msgpack", "messagepack", "cbor", "bincode", "postcard", "rkyv", "flatbuffers", "capnp", "toml", "yaml", "json5", "jsonc", "ujson", "orjson", "simdjson", "gson", "moshi", "kotlinx.serialization", "superjson", "devalue", "msgspec"]),
    ("an error handling library for error types and propagating errors", &["anyhow", "thiserror", "eyre", "color-eyre", "snafu", "miette", "error-stack", "displaydoc", "neverthrow", "ts-results"]),
    ("a logging library for tracing and log output", &["tracing", "tracing-subscriber", "env logger", "log4j", "logback", "slf4j", "winston", "pino", "loguru", "structlog", "zap", "zerolog", "slog", "flexi logger", "log4rs", "simplelog", "bunyan", "consola", "tslog", "logrus", "glog", "spdlog", "serilog", "nlog", "log4net", "monolog", "lograge", "semantic logger", "logbook"]),
    ("an async runtime for concurrency", &["tokio", "async-std", "smol", "asyncio", "trio", "gevent", "crossbeam", "futures", "glommio", "monoio", "anyio", "curio", "uvloop", "eventlet", "kotlinx.coroutines", "coroutines", "goroutines", "virtual threads", "akka", "pekko", "rxjs", "rxjava"]),
    ("an HTTP client library for making requests", &["reqwest", "ureq", "hyper", "requests", "httpx", "aiohttp", "axios", "ky", "got", "okhttp", "retrofit", "node-fetch", "undici", "superagent", "ofetch", "wretch", "isahc", "attohttpc", "libcurl", "urllib3", "urllib", "httplib2", "treq", "faraday", "httparty", "rest-client", "typhoeus", "guzzle", "resty", "go-resty", "net http", "alamofire", "urlsession", "ktor client", "feign", "webclient", "resttemplate", "dio"]),
    ("a benchmarking tool for performance measurement", &["criterion", "divan", "hyperfine", "pytest-benchmark", "benchmark.js", "tinybench", "jmh", "k6", "locust", "jmeter", "wrk", "codspeed", "bencher", "mitata", "pyperf", "asv", "benchmarkdotnet", "google benchmark", "iai", "iai-callgrind"]),
    ("a property-based testing or fuzzing tool with randomized inputs", &["proptest", "quickcheck", "hypothesis", "fast-check", "cargo-fuzz", "afl", "libfuzzer", "jazzer", "atheris", "honggfuzz", "go-fuzz", "jqf", "fuzzcheck", "bolero", "jsverify", "scalacheck", "fscheck", "hedgehog", "test.check", "schemathesis"]),
    ("a snapshot testing tool with golden files", &["insta", "syrupy", "jest snapshots", "approvaltests", "expect-test", "pytest-snapshot", "snapshottest", "jest-image-snapshot"]),
    ("a mocking library for test doubles", &["mockall", "mockito", "unittest.mock", "sinon", "msw", "wiremock", "nock", "responses", "mockery", "gomock", "pytest-mock", "mockk", "easymock", "powermock", "jmock", "moq", "nsubstitute", "fakeiteasy", "testdouble", "mountebank", "mockserver", "httpretty", "vcr", "vcrpy", "pollyjs", "betamax", "freezegun", "time-machine"]),
    ("a code coverage tool for test coverage", &["codecov", "coveralls", "tarpaulin", "cargo-llvm-cov", "istanbul", "nyc", "coverage.py", "jacoco", "c8", "llvm-cov", "grcov", "gcov", "lcov", "simplecov", "kcov", "openclover", "cobertura", "dotcover", "coverlet", "gocov"]),
    ("a terminal UI library for interactive prompts", &["dialoguer", "inquire", "ratatui", "crossterm", "indicatif", "inquirer", "prompts", "rich", "textual", "questionary", "bubbletea", "ink", "clack", "enquirer", "ora", "kleur", "picocolors", "owo-colors", "termion", "cursive", "tui-rs", "bubbles", "lipgloss", "promptui", "urwid", "npyscreen", "tqdm", "yaspin", "listr2", "prompt toolkit", "simple-term-menu"]),
    ("an encryption tool for cryptography, encrypting files and protecting secrets", &["age", "gpg", "gnupg", "openssl", "libsodium", "ring", "rustls", "git-crypt", "kms", "bcrypt", "argon2", "sodiumoxide", "dryoc", "aws kms", "cloud kms", "tink", "paseto", "nacl", "tweetnacl", "pynacl", "pycryptodome", "bouncycastle", "bouncy castle", "webcrypto", "boringssl", "libressl", "wolfssl", "mbedtls", "scrypt", "pbkdf2", "sops"]),
    ("a release tool for packaging and distributing binaries", &["cargo-dist", "goreleaser", "semantic-release", "release-please", "changesets", "cargo-release", "fpm", "electron-builder", "pyinstaller", "twine", "jreleaser", "release-it", "np", "standard-version", "maturin", "setuptools", "flit", "nuitka", "pkg", "nexe", "electron-forge", "fastlane", "appcenter", "testflight", "msix", "inno setup", "wix toolset", "nsis", "appimage", "snapcraft", "cargo-deb", "cargo-binstall", "nfpm", "cpack"]),
    ("a changelog generator", &["git-cliff", "conventional-changelog", "towncrier", "keep a changelog", "release-drafter", "auto-changelog", "github-changelog-generator", "changie", "knope", "cocogitto", "commitizen", "convco"]),
    ("a git hooks tool that runs pre-commit checks", &["husky", "lefthook", "pre-commit", "lint-staged", "overcommit", "simple-git-hooks", "yorkie", "cargo-husky", "rusty-hook", "prek"]),
    ("a type checker for static types", &["mypy", "pyright", "typescript", "flow", "sorbet", "pyre", "pytype", "basedpyright", "ty", "pyrefly", "tsc", "rbs", "typeprof", "dialyzer"]),
    ("a data quality tool that validates and tests datasets", &["great expectations", "soda", "pandera", "deequ", "elementary", "monte carlo", "dbt-expectations", "re data", "datafold", "bigeye", "anomalo", "metaplane", "sifflet", "acceldata", "whylabs", "pointblank", "cuallee"]),
    ("a data ingestion tool with ELT connectors that sync data from sources", &["airbyte", "fivetran", "stitch", "meltano", "singer", "debezium", "hevo", "dlt", "rivery", "rudderstack", "hightouch", "polytomic", "kafka connect", "cloudquery", "steampipe", "matillion", "talend", "informatica", "aws dms", "datastream"]),
    ("a BI tool for business dashboards and reporting", &["metabase", "looker", "tableau", "power bi", "superset", "mode", "redash", "lightdash", "hex", "sigma", "rill", "cube.js", "holistics", "thoughtspot", "domo", "qlik", "qlik sense", "sisense", "periscope", "chartio", "google data studio", "looker studio", "data studio", "quicksight", "amazon quicksight"]),
    ("a CRM for sales and customer data", &["salesforce", "hubspot", "pipedrive", "zoho", "attio", "freshsales", "zoho crm", "dynamics 365", "microsoft dynamics", "sugarcrm", "insightly", "keap"]),
    ("a customer support help desk", &["zendesk", "intercom", "freshdesk", "front", "help scout", "tawk.to", "livechat", "olark", "gorgias", "kustomer", "helpshift", "chatwoot", "pylon", "zoho desk", "jira service management", "servicenow", "frontapp"]),
    ("a columnar file format for data storage", &["parquet", "avro", "orc", "delta lake", "iceberg", "hudi", "json lines", "jsonl", "ndjson", "zarr", "hdf5", "netcdf"]),
    ("a hosted cache, serverless Redis", &["upstash", "elasticache", "momento", "redis cloud", "redis enterprise", "memorystore", "azure cache for redis"]),
    ("a hosted Postgres, a managed database", &["neon", "supabase", "rds", "cloud sql", "aiven", "crunchy bridge", "timescale", "xata", "prisma postgres", "heroku postgres", "render postgres", "fly postgres", "amazon rds", "alloydb", "tembo", "elephantsql", "scalegrid"]),
    ("a launcher app, a Spotlight replacement for productivity", &["raycast", "alfred", "spotlight", "ulauncher", "wox", "flow launcher", "powertoys", "powertoys run", "launchbar", "quicksilver", "rofi", "dmenu", "wofi", "fuzzel", "krunner", "keypirinha", "listary"]),
    ("a notes app, a knowledge base and personal wiki for notes and docs", &["obsidian", "logseq", "bear", "evernote", "roam", "apple notes", "confluence", "joplin", "standard notes", "simplenote", "capacities", "tana", "anytype", "heptabase", "remnote", "dendron", "zettlr", "typora", "ia writer", "drafts", "onenote", "google keep", "notability", "goodnotes", "devonthink", "workflowy", "dynalist", "siyuan", "trilium", "affine", "silverbullet", "org-mode", "org mode", "vimwiki", "zk"]),
    ("a shell prompt for terminal customization", &["starship", "oh my zsh", "powerlevel10k", "pure", "posh", "powerline", "prezto", "zim", "antidote", "zinit", "oh-my-fish", "oh my posh"]),
    ("a dotfiles manager", &["chezmoi", "stow", "yadm", "dotbot", "home-manager", "home manager", "rcm", "dotdrop", "mackup"]),
    ("a tiling window manager", &["rectangle", "yabai", "aerospace", "amethyst", "i3", "sway", "hyprland", "moom", "divvy", "bettersnaptool", "swish", "fancyzones", "komorebi", "glazewm", "bspwm", "dwm", "xmonad", "qtile", "openbox", "niri", "paperwm", "pop shell"]),
    ("a password manager, a secrets vault", &["bitwarden", "keepass", "lastpass", "dashlane", "keychain", "1password", "proton pass", "nordpass", "keepassxc", "enpass", "roboform", "passbolt", "vaultwarden", "gopass", "apple passwords", "icloud keychain"]),
    ("a video call app for meetings", &["zoom", "google meet", "teams", "webex", "whereby", "jitsi", "jitsi meet", "tuple", "facetime", "skype", "riverside", "huddle", "huddles"]),
    ("a calendar app for scheduling", &["google calendar", "outlook", "calendly", "fantastical", "notion calendar", "amie", "vimcal", "busycal", "apple calendar", "ical", "cal.com", "savvycal", "reclaim.ai", "sunsama", "akiflow", "doodle", "zcal"]),
    ("a music app for focus", &["spotify", "apple music", "youtube music", "deezer", "soundcloud", "bandcamp", "amazon music", "brain.fm", "endel", "noisli", "last.fm", "plexamp", "qobuz"]),
    ("a web browser for websites", &["chrome", "firefox", "safari", "arc", "brave", "edge", "chromium", "vivaldi", "zen browser", "librewolf", "tor browser", "waterfox", "floorp", "ladybird", "qutebrowser", "microsoft edge", "google chrome"]),
    ("a diagramming tool for architecture diagrams", &["mermaid", "excalidraw", "draw.io", "plantuml", "lucidchart", "miro", "tldraw", "d2", "graphviz", "structurizr", "c4", "c4 model", "diagrams.net", "lucid", "figjam", "eraser", "eraser.io", "kroki", "nomnoml", "ditaa", "omnigraffle", "visio", "cloudcraft", "icepanel", "ilograph"]),
    ("an API gateway for rate limiting", &["kong", "apigee", "tyk", "api gateway", "aws api gateway", "azure api management", "gravitee", "krakend", "zuul", "spring cloud gateway", "apisix", "apache apisix", "wso2", "mulesoft", "zuplo", "unkey"]),
    ("a service mesh", &["istio", "linkerd", "consul", "cilium", "kuma", "aws app mesh", "app mesh", "traefik mesh", "consul connect", "calico", "flannel"]),
    ("a GitOps tool for continuous delivery", &["argo cd", "argocd", "flux", "spinnaker", "octopus deploy", "fluxcd", "argo rollouts", "codefresh", "keptn", "werf", "kargo", "devtron", "capistrano", "kamal", "deployer"]),
    ("a realtime service for websockets and live updates", &["socket.io", "pusher", "ably", "liveblocks", "partykit", "soketi", "centrifugo", "phoenix channels", "action cable", "actioncable", "signalr", "mercure", "firebase realtime database", "supabase realtime", "uwebsockets", "sockjs", "pubnub", "getstream", "sendbird", "electric sql", "electricsql", "yjs", "y.js", "automerge", "replicache"]),
    ("a CMS for content management", &["contentful", "sanity", "strapi", "wordpress", "ghost", "payload", "prismic", "storyblok", "directus", "keystonejs", "tinacms", "decap cms", "netlify cms", "builder.io", "hygraph", "graphcms", "datocms", "craft cms", "drupal", "joomla", "umbraco", "wagtail", "django cms", "statamic", "kirby", "grav", "contentlayer", "outstatic", "plasmic", "webflow", "squarespace", "wix"]),
    ("an e-commerce platform", &["shopify", "woocommerce", "magento", "bigcommerce", "medusa", "saleor", "commercetools", "vendure", "sylius", "prestashop", "opencart", "spree", "solidus", "shopware", "snipcart", "gumroad", "etsy", "ecwid", "nopcommerce"]),
    ("an i18n tool for translations and localization", &["i18next", "react-intl", "lokalise", "crowdin", "phrase", "fluent", "gettext", "lingui", "formatjs", "next-intl", "next-i18next", "vue-i18n", "ngx-translate", "transloco", "polyglot", "tolgee", "weblate", "transifex", "localazy", "smartling", "inlang", "paraglide", "i18n-js", "typesafe-i18n", "poedit"]),
    ("an image processing and media tool", &["sharp", "imagemagick", "ffmpeg", "imgix", "mux", "libvips", "vips", "graphicsmagick", "squoosh", "thumbor", "imageproxy", "jimp", "handbrake", "gstreamer", "video.js", "hls.js", "shaka player", "vimeo", "wistia", "cloudflare stream", "api.video", "mediaconvert"]),
    ("a PDF generation tool for documents", &["puppeteer", "wkhtmltopdf", "pdfkit", "react-pdf", "weasyprint", "typst", "latex", "pdf-lib", "pdfmake", "jspdf", "reportlab", "fpdf", "tcpdf", "dompdf", "mpdf", "princexml", "pagedjs", "gotenberg", "docraptor", "pdfmonkey", "pdf.js", "pdfjs", "pdfplumber", "pypdf", "pymupdf", "poppler", "ghostscript", "pandoc", "itext", "pdfbox", "python-docx", "openpyxl", "xlsxwriter", "exceljs", "sheetjs"]),
    ("a job scheduler for cron jobs and recurring tasks", &["cron", "crontab", "eventbridge", "cloud scheduler", "hangfire", "quartz", "rufus", "sidekiq-cron", "node-cron", "apscheduler", "celery beat", "cronitor", "ofelia", "systemd timers", "launchd", "cronjob", "kubernetes cronjob", "quartz.net"]),
    ("an LLM API, an AI model provider", &["openai", "anthropic", "bedrock", "vertex ai", "ollama", "openrouter", "together ai", "groq", "mistral", "cohere", "voyage ai", "fireworks ai", "azure openai", "google ai studio", "deepseek", "xai", "cerebras", "sambanova", "deepinfra", "anyscale", "modal", "baseten", "lm studio", "llamafile", "litellm", "portkey", "openai api", "claude api"]),
    ("an LLM framework for agents and RAG", &["langchain", "llamaindex", "dspy", "haystack", "semantic kernel", "vercel ai sdk", "mcp", "autogen", "crewai", "crew ai", "langgraph", "pydantic ai", "pydanticai", "outlines", "mastra", "smolagents", "agno", "phidata", "letta", "memgpt", "mem0", "zep", "openai agents sdk", "claude agent sdk", "ai sdk", "genkit", "spring ai", "langchain4j", "txtai", "fastmcp"]),
    ("a Rust web framework, an HTTP server", &["axum", "actix-web", "rocket", "warp", "poem", "tower", "pavex", "ntex", "trillium", "viz"]),
    ("a database migration tool for schema changes", &["flyway", "liquibase", "alembic", "goose", "dbmate", "atlas", "knex", "sqitch", "prisma migrate", "drizzle-kit", "django migrations", "rails migrations", "golang-migrate", "sqlx migrate", "diesel migrations", "phinx", "yoyo", "migra", "skeema", "bytebase", "pgroll"]),
    ("a web scraping and crawling tool", &["scrapy", "beautifulsoup", "playwright", "crawlee", "selenium", "cheerio", "jsdom", "colly", "nokogiri", "mechanize", "lxml", "selectolax", "parsel", "apify", "firecrawl", "browserless", "browserbase", "scrapingbee", "zenrows", "bright data", "trafilatura", "newspaper3k", "goquery", "requests-html"]),
    ("a form library for form validation", &["react-hook-form", "formik", "final-form", "react final form", "vee-validate", "felte", "superforms", "tanstack form", "formkit", "redux-form", "wtforms", "simple form"]),
    ("a router for URLs and routing", &["react router", "tanstack router", "vue router", "wouter", "vue-router", "angular router", "reach router", "navigo", "react navigation", "expo router", "go router", "itty-router"]),
    ("a component library, a design system", &["radix", "headless ui", "ant design", "mantine", "daisyui", "vuetify", "storybook", "primereact", "primevue", "primeng", "element plus", "element ui", "naive ui", "quasar", "arco design", "blueprint", "blueprintjs", "fluent ui", "carbon design", "grommet", "rebass", "nextui", "heroui", "park ui", "ark ui", "react aria", "react spectrum", "kobalte", "melt ui", "bits ui", "flowbite", "preline", "magic ui", "react-bootstrap", "reactstrap", "onsen ui", "framework7", "shoelace", "web awesome", "angular material", "material web"]),
    ("a charting library for data visualization", &["d3", "chart.js", "recharts", "echarts", "plotly", "matplotlib", "seaborn", "vega", "highcharts", "nivo", "observable plot", "apexcharts", "chartist", "c3", "billboard.js", "visx", "uplot", "lightweight-charts", "amcharts", "anychart", "zingchart", "bokeh", "altair", "plotnine", "ggplot2", "ggplot", "pygal", "holoviews", "hvplot", "vega-lite", "cytoscape", "vis.js", "antv", "unovis", "layerchart", "chartjs"]),
    ("a maps and geolocation service", &["mapbox", "leaflet", "google maps", "openstreetmap", "postgis", "maplibre", "openlayers", "cesium", "deck.gl", "kepler.gl", "here maps", "tomtom", "esri", "arcgis", "qgis", "geopandas", "shapely", "turf.js", "h3", "nominatim", "pelias", "osrm", "graphhopper", "protomaps", "pmtiles", "geoserver", "gdal", "mapkit", "apple maps", "bing maps", "what3words"]),
    ("a stream processing engine, streaming SQL", &["flink", "ksqldb", "materialize", "risingwave", "spark streaming", "beam", "dataflow", "kafka streams", "spark structured streaming", "apache storm", "samza", "bytewax", "arroyo", "decodable", "timeplus", "quix", "apache flink", "apache beam"]),
    ("a graph database for connected data", &["neo4j", "amazon neptune", "dgraph", "memgraph", "tigergraph", "arangodb", "janusgraph", "neo4j aura"]),
    ("a time-series database for metrics over time", &["influxdb", "timescaledb", "questdb", "victoriametrics", "graphite", "opentsdb", "kdb+"]),
    ("a SQL transformation framework that builds tables from SQL models", &["dbt", "dbt core", "dbt cloud", "sqlmesh", "dataform"]),
    ("a static site generator that builds websites", &["jekyll", "hugo", "eleventy", "11ty", "hexo", "zola", "pelican", "middleman", "bridgetown", "lume", "gatsby", "astro"]),
    ("a security scanner that finds vulnerabilities in code and dependencies", &["snyk", "trivy", "grype", "semgrep", "codeql", "bandit", "gitleaks", "trufflehog", "cargo-audit", "cargo audit", "npm audit", "pip-audit", "osv-scanner", "mend", "whitesource", "owasp zap", "zap", "burp suite", "checkov", "tfsec", "kics", "sonatype", "black duck", "anchore", "clair"]),
    ("a dependency update bot that opens upgrade pull requests", &["dependabot", "renovate", "renovatebot", "depfu", "pyup"]),
    ("a task runner for project commands and scripts", &["justfile", "taskfile", "go-task", "rake", "cargo-make", "invoke", "doit", "npm scripts", "makefile"]),
    ("a monorepo build system", &["turborepo", "nx", "lerna", "moonrepo", "bazel", "buck2", "pnpm workspaces", "yarn workspaces", "cargo workspaces"]),
    ("a desktop app framework for building desktop applications", &["electron", "tauri", "wails", "neutralinojs", "nw.js", "qt", "gtk", "wxwidgets", "winui", "wpf", "winforms", "avalonia", "appkit", "egui", "slint", "fyne", "javafx", "tkinter", "pyqt", "pyside", "kivy", "imgui", "dear imgui"]),
    ("an MLOps tool for experiment tracking and model deployment", &["mlflow", "wandb", "clearml", "dvc", "kubeflow", "sagemaker", "amazon sagemaker", "bentoml", "seldon", "kserve", "neptune.ai", "zenml", "metaflow", "vertex ai"]),
    ("a model serving engine that runs LLMs for inference", &["vllm", "tgi", "text-generation-inference", "triton", "triton inference server", "llama.cpp", "lm studio", "tensorrt-llm", "sglang", "ollama", "mlc-llm", "exllama"]),
    ("an NLP library for text processing", &["spacy", "nltk", "gensim", "textblob", "hugging face tokenizers", "tokenizers", "sentencepiece", "tiktoken"]),
    ("a computer vision library for images", &["opencv", "scikit-image", "torchvision", "albumentations", "yolo", "ultralytics", "detectron2", "mediapipe"]),
    ("an application server that runs the web app process", &["gunicorn", "uvicorn", "puma", "pm2", "php-fpm", "uwsgi", "hypercorn", "tomcat", "jetty", "wildfly", "frankenphp", "roadrunner", "iis"]),
    ("a tunnel that exposes localhost to the internet", &["ngrok", "cloudflare tunnel", "cloudflared", "localtunnel", "tailscale funnel", "zrok", "localhost.run"]),
    ("a VPN for private network access", &["tailscale", "wireguard", "openvpn", "zerotier", "netbird", "headscale", "cloudflare warp", "warp", "nordvpn", "mullvad", "protonvpn", "expressvpn", "cisco anyconnect", "anyconnect", "globalprotect", "pritunl", "twingate", "zscaler", "cloudflare access", "cloudflare zero trust"]),
    ("a reproducible development environment tool", &["devbox", "devenv", "nix", "nix-shell", "flox", "devcontainers", "dev containers", "gitpod", "github codespaces", "codespaces", "coder", "daytona", "devpod", "vagrant", "cloud9"]),
    ("a virtual machine app for running other operating systems", &["virtualbox", "vmware", "vmware fusion", "parallels", "parallels desktop", "utm", "multipass", "qemu", "kvm", "hyper-v", "proxmox", "vagrant", "xen"]),
    ("a package registry where packages are published", &["npmjs", "npm registry", "pypi", "crates.io", "rubygems", "maven central", "nuget.org", "packagist", "hex.pm", "jsr", "verdaccio", "artifactory", "github packages", "codeartifact", "cloudsmith", "gemfury"]),
    ("a schema validation library that validates data", &["zod", "yup", "valibot", "joi", "ajv", "class-validator", "io-ts", "typebox", "arktype", "pydantic", "marshmallow", "cerberus", "voluptuous", "jsonschema", "json schema", "superstruct"]),
    ("a load testing tool that simulates traffic", &["k6", "locust", "jmeter", "gatling", "vegeta", "wrk", "bombardier", "oha", "tsung", "apachebench"]),
    ("a profiler for finding performance bottlenecks", &["perf", "flamegraph", "cargo-flamegraph", "samply", "py-spy", "scalene", "cprofile", "pyinstrument", "memray", "valgrind", "callgrind", "heaptrack", "instruments", "pprof", "async-profiler", "jprofiler", "yourkit", "visualvm", "dottrace", "clinic.js", "0x", "superluminal", "vtune", "dhat", "blackfire"]),
    ("a debugger for stepping through code", &["gdb", "lldb", "rr", "pdb", "ipdb", "pudb", "debugpy", "delve", "dlv", "chrome devtools", "devtools", "xdebug", "windbg", "x64dbg", "byebug"]),
    ("a test data generator for fixtures and fake data", &["faker", "factory boy", "factory bot", "model bakery", "mimesis"]),
    ("a visual regression testing service for screenshots", &["chromatic", "applitools", "backstopjs", "lost-pixel"]),
    ("a contract testing tool for APIs between services", &["pactflow", "spring cloud contract", "specmatic"]),
    ("a TLS certificate tool for HTTPS certificates", &["letsencrypt", "certbot", "cert-manager", "mkcert", "step-ca", "smallstep", "acme.sh", "zerossl", "digicert"]),
    ("a hardware security key for two-factor login", &["yubikey", "solokey", "nitrokey", "titan key", "google titan", "onlykey"]),
    ("an authenticator app for two-factor codes", &["authy", "google authenticator", "microsoft authenticator", "2fas", "aegis", "raivo"]),
    ("a commit message convention", &["conventional commits", "gitmoji", "commitizen", "semantic commits"]),
    ("an authorization library for permissions and access control", &["opa", "open policy agent", "cerbos", "casbin", "oso", "spicedb", "openfga", "permit.io", "zanzibar", "authzed", "aws verified permissions", "iam"]),
    ("a cloud virtual machine, a server", &["ec2", "compute engine", "gce", "azure vm", "droplet", "droplets", "lightsail", "vps", "bare metal"]),
    ("a date and time library", &["moment.js", "dayjs", "date-fns", "luxon", "chrono", "jiff", "dateutil", "joda-time"]),
    ("a utility library of helper functions", &["lodash", "underscore", "ramda", "remeda", "radash", "es-toolkit", "itertools", "toolz", "more-itertools", "guava", "apache commons", "abseil"]),
    ("a parser generator or parsing library", &["nom", "chumsky", "lalrpop", "antlr", "tree-sitter", "peg.js", "ohm", "pyparsing", "parsimmon", "chevrotain", "nearley", "yacc"]),
    ("a configuration library for settings and environment variables", &["figment", "config-rs", "confy", "koanf", "dynaconf", "omegaconf", "python-decouple", "pydantic-settings", "cosmiconfig", "envalid", "t3-env"]),
    ("a dependency injection framework", &["guice", "inversify", "tsyringe", "koin", "autofac", "ninject"]),
    ("a local mail catcher for testing email", &["mailpit", "mailhog", "maildev", "smtp4dev", "mailtrap"]),
    ("a captcha and bot protection service", &["recaptcha", "hcaptcha", "turnstile", "cloudflare turnstile", "friendly captcha", "arkose"]),
    ("a translation service for text", &["deepl", "google translate", "amazon translate", "azure translator"]),
    ("a speech-to-text and transcription service", &["deepgram", "assemblyai", "speechmatics", "elevenlabs", "aws transcribe", "google speech-to-text", "rev.ai"]),
    ("an image generation model", &["midjourney", "dall-e", "stable diffusion", "comfyui", "automatic1111", "ideogram", "imagen", "sora"]),
    ("an embedding model for vectors and semantic search", &["text-embedding-3-small", "text-embedding-3-large", "text-embedding-ada-002", "ada-002", "bge", "e5", "gte", "nomic-embed", "nomic embed", "jina embeddings", "all-minilm-l6-v2", "minilm", "model2vec", "cohere embed"]),
    ("an LLM observability and evaluation tool for traces and prompts", &["langfuse", "langsmith", "helicone", "braintrust", "promptfoo", "arize", "arize phoenix", "humanloop", "agenta", "opik", "lunary", "ragas", "deepeval", "trulens"]),
    ("a customer feedback and feature request tool", &["canny", "productboard", "uservoice", "featurebase"]),
    ("an accounting and invoicing service", &["quickbooks", "xero", "freshbooks", "invoice ninja", "freeagent", "pennylane"]),
    ("an HR and payroll service", &["gusto", "deel", "rippling", "bamboohr", "personio", "workday", "adp", "justworks", "hibob"]),
    ("a time tracking app", &["toggl", "toggl track", "clockify", "rescuetime", "wakatime", "everhour"]),
    ("an e-signature service for signing documents", &["docusign", "hellosign", "dropbox sign", "pandadoc", "adobe sign"]),
    ("a to-do app for personal tasks", &["todoist", "things 3", "omnifocus", "ticktick", "microsoft to do", "any.do", "taskwarrior", "apple reminders"]),
    ("a messaging app for chatting with people", &["whatsapp", "telegram", "imessage", "wechat", "viber", "signal messenger", "facebook messenger"]),
    ("an email client or email provider", &["superhuman", "gmail", "apple mail", "thunderbird", "spark mail", "fastmail", "proton mail", "protonmail", "mimestream", "airmail", "mutt", "neomutt", "aerc", "himalaya", "hey.com"]),
    ("a screen recording tool for demos and videos", &["loom", "obs", "obs studio", "screen studio", "kap", "camtasia", "cleanshot", "cleanshot x", "shottr", "flameshot", "greenshot", "snagit", "sharex", "monosnap"]),
    ("a cloud IDE, a browser-based dev environment", &["stackblitz", "codesandbox", "replit", "gitpod", "codespaces", "github codespaces"]),
    ("a WebAssembly runtime", &["wasmtime", "wasmer", "wasmedge", "wazero", "wasi"]),
    ("a JSON command-line processor", &["jq", "yq", "fx", "gron", "jless", "dasel", "jaq"]),
    ("a fuzzy finder or command-line search tool for files and text", &["fzf", "skim", "fd", "ripgrep", "rg", "ag", "ack", "ugrep", "the silver searcher"]),
    ("a git client or interface for working with git", &["lazygit", "tig", "gitui", "gitkraken", "sourcetree", "github desktop", "git-town", "gh", "github cli", "gh cli", "glab", "magit", "gitlens", "sublime merge", "smartgit", "gitbutler"]),
    ("a diff tool for comparing changes", &["difftastic", "git-delta", "diff-so-fancy", "meld", "kdiff3", "beyond compare", "kaleidoscope", "vimdiff"]),
    ("a system monitor for CPU and memory usage", &["htop", "btop", "glances", "btm", "iotop", "nvtop", "activity monitor", "istat menus"]),
    ("a backup tool for files and data", &["restic", "borg", "borgbackup", "rclone", "rsync", "time machine", "arq", "duplicati", "kopia", "timeshift", "rsnapshot", "carbon copy cloner", "velero", "backblaze"]),
    ("a file sync and cloud storage service", &["dropbox", "google drive", "icloud", "icloud drive", "onedrive", "syncthing", "mega", "pcloud", "nextcloud", "owncloud", "sync.com", "resilio"]),
    ("an SSH client for remote servers", &["ssh", "mosh", "putty", "termius", "eternal terminal", "openssh", "tmate", "sshuttle", "autossh"]),
    ("a DNS ad blocker for the home network", &["pi-hole", "pihole", "adguard home", "adguard", "nextdns", "blocky", "ublock origin"]),
    ("a home automation platform", &["home assistant", "homebridge", "openhab", "hubitat", "smartthings", "homekit", "node-red", "zigbee2mqtt", "domoticz"]),
    ("a media server for films and music", &["plex", "jellyfin", "emby", "kodi", "navidrome", "infuse"]),
    ("a NAS, network storage for files", &["synology", "qnap", "truenas", "unraid", "openmediavault"]),
    ("a router or network hardware", &["fritz box", "fritzbox", "ubiquiti", "unifi", "eero", "mikrotik", "pfsense", "opnsense", "openwrt", "tp-link", "netgear"]),
    ("a single-board computer or microcontroller for hardware projects", &["raspberry pi", "arduino", "esp32", "esp8266", "jetson nano", "orange pi", "beaglebone", "rp2040", "raspberry pi pico", "teensy"]),
    ("a mechanical keyboard", &["keychron", "hhkb", "ergodox", "moonlander", "kinesis", "kinesis advantage", "corne", "nuphy", "das keyboard", "zsa voyager"]),
    ("a keyboard layout for typing", &["colemak", "dvorak", "qwerty", "azerty", "workman", "colemak-dh"]),
    ("keyboard firmware for custom keyboards", &["qmk", "zmk"]),
    ("a monospace font for coding", &["jetbrains mono", "fira code", "cascadia code", "source code pro", "iosevka", "berkeley mono", "monaspace", "ibm plex mono", "sf mono", "menlo", "consolas", "inconsolata", "victor mono", "operator mono", "commit mono", "geist mono", "nerd font", "nerd fonts"]),
    ("a color theme for the editor and terminal", &["dracula", "catppuccin", "gruvbox", "nord", "solarized", "one dark", "tokyo night", "tokyonight", "monokai", "rose pine", "rosé pine", "everforest", "kanagawa", "ayu", "night owl"]),
    ("a keyboard remapping and automation tool", &["karabiner", "karabiner-elements", "hammerspoon", "keyboard maestro", "autohotkey", "bettertouchtool", "espanso", "textexpander"]),
    ("a clipboard manager for clipboard history", &["maccy", "clipy", "flycut", "copyq", "ditto", "pastebot"]),
    ("a game engine", &["unity", "unreal engine", "unreal", "godot", "bevy", "phaser", "defold", "gamemaker", "love2d", "monogame", "pygame", "raylib", "cocos2d"]),
    ("a 3D graphics library", &["three.js", "babylon.js", "react three fiber", "r3f", "playcanvas", "pixi.js", "pixijs", "webgl", "webgpu"]),
    ("an internal tool builder for admin panels", &["retool", "appsmith", "tooljet", "budibase", "superblocks", "forest admin", "react-admin", "refine", "adminjs", "django admin", "active admin", "filament", "laravel nova"]),
    ("a data app framework for dashboards in Python", &["streamlit", "plotly dash", "gradio", "voila", "nicegui", "solara", "taipy"]),
    ("a reverse ETL tool that syncs warehouse data to business apps", &["hightouch", "polytomic"]),
    ("a deployment tool that ships code to servers", &["capistrano", "kamal", "deployer", "ansistrano"]),
    ("a merge queue or pull request automation bot", &["mergify", "kodiak", "bors", "merge queue"]),
    ("a code review tool for pull requests", &["coderabbit", "reviewable", "gerrit", "pullapprove"]),
    ("a code search tool", &["sourcegraph", "grep.app", "opengrok", "livegrep"]),
    ("a video hosting and streaming service", &["mux", "vimeo", "wistia", "cloudflare stream", "api.video", "jw player", "brightcove"]),
    ("a form builder for surveys", &["typeform", "google forms", "jotform", "formspree", "surveymonkey", "qualtrics"]),
    ("an uptime monitor and status page", &["pingdom", "uptime kuma", "uptimerobot", "checkly", "statuspage", "better uptime", "instatus", "cronitor", "healthchecks.io", "statuscake"]),
    ("a distributed tracing tool that follows requests across services", &["jaeger", "zipkin", "lightstep", "aws x-ray", "x-ray", "cloud trace"]),
    ("an observability pipeline that routes logs and metrics", &["cribl", "fluent bit", "fluentd", "otel collector", "opentelemetry collector"]),
    ("a stacked diffs tool", &["graphite", "git-branchless", "ghstack", "spr"]),
];

/// Tool names that are also everyday words: they count only when the
/// sentence is about software (another known tool, or a word like "deploy").
#[rustfmt::skip]
const AMBIGUOUS: &[&str] = &[
    "rust", "swift", "ruby", "java", "spark", "render", "railway", "square", "linear", "notion", "vault",
    "warp", "kitty", "hex", "arrow", "lambda", "solid", "remix", "express", "flask", "phoenix", "gin",
    "emotion", "apache", "oracle", "chef", "puppet", "temporal", "segment", "heap", "chroma", "neon",
    "aurora", "bash", "fish", "make", "node", "git", "cursor", "claude", "gemini", "codex", "sketch", "expo",
    "lit", "hono", "koa", "drone", "nomad", "helm", "vite", "rest", "black", "sops", "nats", "ses", "r2",
    "s3", "ecs", "mui", "nx", "uv", "pdm", "hatch", "apt", "brew", "maven", "plausible", "fathom",
    "observable", "marimo", "bruno", "insomnia", "envoy", "caddy", "kinesis", "celery", "vue", "angular",
    "react", "svelte", "preact", "alpine.js", "polars", "dask", "keras", "colab", "zed", "helix", "emacs",
    "sentry", "datadog", "grafana", "honeycomb", "splunk", "age", "ring", "insta", "tracing", "front", "mode",
    "sigma", "soda", "bear", "pure", "stow", "rectangle", "zoom", "teams", "outlook", "arc", "edge", "chrome",
    "safari", "brave", "flux", "phrase", "fluent", "sharp", "cron", "atlas", "goose", "poem", "tower",
    "rocket", "beam", "flink", "ink", "rich", "prompts", "textual", "click", "typer", "ky", "got", "kong",
    "consul", "ghost", "payload", "medusa", "keychain", "spotify", "ruff", "hypothesis", "responses",
    "elementary", "monte carlo", "singer", "stitch", "hevo", "looker", "pipedrive", "intercom", "salesforce",
    "hubspot", "mcp", "flow", "pdfkit", "latex", "mux", "mapbox", "sway", "i3", "amethyst", "miro", "groq",
    "mistral", "anthropic", "openai", "together ai", "momento", "timescale", "spotlight", "alfred", "roam",
    "logseq", "obsidian", "raycast", "starship", "orbstack", "lima", "harbor", "quay", "smol", "trio",
    "hyper", "requests", "divan", "criterion", "openssl", "gpg", "kms", "fpm", "twine", "bcrypt", "argon2",
    "conan", "eclipse", "glitch", "amplify", "woodpecker", "concourse", "semaphore", "d1", "h2", "dragonfly",
    "vespa", "synapse", "pinot", "pulsar", "rq", "hatchet", "ent", "seq", "jj", "sapling", "starlight",
    "karma", "cucumber", "tox", "spock", "jasmine", "chai", "maestro", "detox", "nightwatch", "xo", "metro",
    "ninja", "gulp", "grunt", "stencil", "elm", "ember", "falcon", "pyramid", "tornado", "sinatra", "spring",
    "meteor", "sails", "revel", "stylus", "stitches", "soap", "dart", "lua", "racket", "delphi", "groovy",
    "julia", "nim", "bun", "cmd", "alpine", "sonoma", "sequoia", "ventura", "kali", "devin", "lovable",
    "cody", "junie", "llama", "sonnet", "haiku", "grok", "o3", "qwen", "framer", "canva", "maui", "argo",
    "kestra", "ibis", "daft", "flax", "hover", "thor", "meow", "cac", "futures", "faraday", "resty", "dio",
    "hedgehog", "vcr", "clack", "ora", "cursive", "bubbles", "tink", "np", "pkg", "flit", "ty", "domo",
    "rill", "pylon", "quicksilver", "capacities", "tana", "drafts", "zk", "zim", "antidote", "moom", "divvy",
    "swish", "tuple", "huddle", "huddles", "doodle", "lucid", "eraser", "d2", "c4", "zuul", "kuma", "calico",
    "flannel", "deployer", "kirby", "grav", "spree", "polyglot", "cohere", "modal", "outlines", "viz",
    "blueprint", "quasar", "altair", "mercure", "webflow", "wix", "squarespace", "etsy", "graphite", "hugo",
    "pelican", "lume", "zap", "renovate", "invoke", "rake", "parallels", "kvm", "xen", "cribl", "spr",
    "ghstack", "sora", "deepl", "refine", "filament", "perf", "instruments", "rr", "meld", "kaleidoscope",
    "gh", "skim", "ack", "ag", "fd", "mega", "icloud", "ssh", "dropbox", "ditto", "unity", "unreal", "godot",
    "defold", "nord", "dracula", "ayu", "loom", "kap", "obs", "plex", "kodi", "infuse", "canny", "iam", "vps",
    "oso", "nom", "ohm", "yacc", "chrono", "underscore", "bge", "e5", "gte", "minilm", "turnstile", "android",
    "arroyo", "bandit", "bombardier", "borg", "electron", "mocha", "nix", "passport", "riverside",
    "superhuman", "telegram", "whereby", "yup", "nyc", "poetry", "delve", "paddle", "devise", "clap",
    "drizzle", "unleash", "gatsby", "windows",
];

/// Words that make a text about software, so ambiguous names count. Not
/// "app", "test", "uses" or "language": in chat history they are everyday
/// words ("a meal planning app", "my blood test"), and hints on such
/// messages cost LongMemEval answers.
#[rustfmt::skip]
const SOFTWARE: &[&str] = &[
    "api", "deploy", "deploys", "deployed", "deployment", "repo", "repository", "server", "servers", "build",
    "builds", "ci", "code", "codebase", "database", "db", "framework", "library", "package", "packages",
    "install", "config", "version", "project", "service", "services", "backend", "frontend", "endpoint",
    "cluster", "container", "script", "scripts", "lint", "editor", "ide", "terminal", "shell", "branch",
    "commit", "release", "staging", "production", "prod", "dev", "query", "queries", "schema", "migration",
    "migrations", "compile", "compiler", "runtime", "sdk", "cli", "webhook", "webhooks", "logs", "errors",
    "monitoring", "written", "stack",
];

/// Words of `text` as matched against the table: lower case, kept together
/// across `.`, `-`, `+` and `#` inside a word ("fly.io", "c++", "c#").
fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '+' | '#')))
        .map(|w| w.trim_matches(|c: char| matches!(c, '.' | '-')).to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether a lowercase word is the name of a known tool ("pnpm", "uv"),
/// leaving out names that are also everyday words.
pub fn is_tool(word: &str) -> bool {
    // By the map: every word of every memory is asked about when an index is built.
    names().at.contains_key(word) && !AMBIGUOUS.contains(&word)
}

/// "Sentry is an error tracking service where exceptions and crash reports
/// show up, like Rollbar and Bugsnag." Plain sentences: the reranker was
/// trained on natural text, not tags, and scores a hint written as one much
/// higher. Well-known peers of the category are named too, since a question
/// often names one ("how do I install pip packages?" for a memory about uv).
fn hint(found: &[&str], category: &str, peers: &[&str]) -> String {
    let list = |xs: &[&str]| match xs {
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    let verb = if found.len() == 1 { "is" } else { "are each" };
    let like = if peers.is_empty() { String::new() } else { format!(", like {}", list(peers)) };
    format!("{} {verb} {category}{like}.", list(found))
}

/// How many peers a hint names (see `hint`). Two and none answered as many
/// category questions on `eval/dev_dataset.json` before the table grew.
const PEERS: usize = 2;

/// `name` as `text` writes it ("Sentry", "Next.js"), or as listed.
fn surface<'a>(text: &'a str, lower: &str, name: &'a str) -> &'a str {
    if lower.len() == text.len() {
        let mut at = 0;
        while let Some(i) = lower[at..].find(name).map(|i| i + at) {
            let end = i + name.len();
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            if edge(lower[..i].chars().next_back()) && edge(lower[end..].chars().next()) {
                return &text[i..end];
            }
            at = end;
        }
    }
    name
}

/// `name` of the table as `text` writes it ("Fly.io"), or as listed.
pub fn as_written<'a>(text: &'a str, name: &'a str) -> &'a str {
    surface(text, &text.to_lowercase(), name)
}

/// Whether two names are spellings of one tool: one is the other with
/// punctuation dropped or a suffix added ("next.js" and "nextjs", "postgres"
/// and "postgresql").
fn same_tool(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (a, b) = (norm(a), norm(b));
    a.starts_with(&b) || b.starts_with(&a)
}

struct Names {
    /// Where each name sits in the table: (category, position), in table order.
    at: HashMap<&'static str, Vec<(usize, usize)>>,
    /// First words of names: a run of words can only be a name if it starts with one.
    first: HashSet<&'static str>,
    /// The most words a name has.
    longest: usize,
}

fn names() -> &'static Names {
    static N: OnceLock<Names> = OnceLock::new();
    N.get_or_init(|| {
        let mut at: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        for (c, (_, names)) in TABLE.iter().enumerate() {
            for (p, n) in names.iter().enumerate() {
                at.entry(n).or_default().push((c, p));
            }
        }
        let first = at.keys().filter_map(|n| n.split(' ').next()).collect();
        let longest = at.keys().map(|n| n.split(' ').count()).max().unwrap_or(1);
        Names { at, first, longest }
    })
}

/// `text` plus a hint per recognised name, e.g. "User prefers pnpm over npm
/// pnpm and npm are each a JavaScript package manager that installs
/// packages and dependencies, like yarn and bun."
pub fn expand(text: &str) -> String {
    let toks = tokens(text);
    with_values(render(text, &toks, find(&toks), PEERS), text)
}

/// `expand` without peers ("pnpm is a JavaScript package manager that
/// installs packages and dependencies."): what the reranker reads, as the
/// peers change none of its answers and cost it time.
pub fn expand_brief(text: &str) -> String {
    let toks = tokens(text);
    with_values(render(text, &toks, find(&toks), 0), text)
}

/// `expanded` followed by the value hints of `text` (see `values`): "Prod
/// Postgres lives in eu-west-1" is about a region.
fn with_values(expanded: String, text: &str) -> String {
    let v = crate::values::hints(text);
    if v.is_empty() { expanded } else { format!("{expanded} {v}") }
}

/// Every (category, position, name) of the table whose name is a run of
/// consecutive words of `toks`, sorted. This runs on every memory when an
/// index is built, so it looks runs up in a map rather than scanning the
/// whole table.
fn find(toks: &[String]) -> Vec<(usize, usize, &'static str)> {
    let names = names();
    let mut hits: Vec<(usize, usize, &'static str)> = Vec::new();
    let mut found_name = |run: &str| {
        if let Some((n, at)) = names.at.get_key_value(run) {
            hits.extend(at.iter().map(|&(c, p)| (c, p, *n)));
        }
    };
    for i in (0..toks.len()).filter(|&i| names.first.contains(toks[i].as_str())) {
        found_name(&toks[i]);
        for j in i + 2..=(i + names.longest).min(toks.len()) {
            found_name(&toks[i..j].join(" "));
        }
    }
    hits.sort_unstable();
    hits.dedup();
    hits
}

/// `text` with a hint per category of `hits` that its context allows.
fn render(text: &str, toks: &[String], hits: Vec<(usize, usize, &'static str)>, npeers: usize) -> String {
    if hits.is_empty() {
        return text.to_string();
    }
    let unambiguous_tool = hits.iter().any(|(_, _, n)| !AMBIGUOUS.contains(n));
    let software = unambiguous_tool || toks.iter().any(|t| SOFTWARE.contains(&t.as_str()));
    let lower = text.to_lowercase();
    let mut hints: Vec<String> = Vec::new();
    for group in hits.chunk_by(|a, b| a.0 == b.0) {
        let (category, members) = TABLE[group[0].0];
        let found: Vec<&str> = group
            .iter()
            .map(|&(_, _, n)| n)
            .filter(|n| software && (*n != "rest" || text.contains("REST")) || !AMBIGUOUS.contains(n))
            .collect();
        if !found.is_empty() {
            // Peers other than the names found, and not another spelling of
            // one already named ("postgresql" after "postgres").
            let mut peers: Vec<&str> = Vec::new();
            for m in members.iter().filter(|m| !AMBIGUOUS.contains(m) && !toks.iter().any(|t| t == *m)) {
                if peers.len() == npeers {
                    break;
                }
                if !found.iter().chain(&peers).any(|f| same_tool(f, m)) {
                    peers.push(m);
                }
            }
            let shown: Vec<&str> = found.iter().map(|n| surface(text, &lower, n)).collect();
            hints.push(hint(&shown, category, &peers));
        }
    }
    if hints.is_empty() { text.to_string() } else { format!("{text} {}", hints.join(" ")) }
}

/// The categories (rows of the table) a lowercase tool name is listed
/// under, in table order: "bun" is a package manager and a runtime.
pub fn categories_of(name: &str) -> Vec<usize> {
    let mut v: Vec<usize> =
        names().at.get(name).map(|at| at.iter().map(|&(c, _)| c).collect()).unwrap_or_default();
    v.dedup();
    v
}

/// `name` as the table spells it, if the table has it.
pub fn known(name: &str) -> Option<&'static str> {
    names().at.get_key_value(name).map(|(n, _)| *n)
}

/// Whether a tool's name is also an everyday word ("gin", "rest").
pub fn everyday(name: &str) -> bool {
    AMBIGUOUS.contains(&name)
}

/// What the tools of row `k` are ("a CI service, continuous integration
/// …"), in the words a question uses.
pub fn category(k: usize) -> &'static str {
    TABLE.get(k).map_or("", |(c, _)| c)
}

/// The row whose category starts with `prefix` ("a testing framework").
pub fn category_index(prefix: &str) -> Option<usize> {
    TABLE.iter().position(|(c, _)| c.starts_with(prefix))
}

/// The tools `text` names, as (category, name, counts): `counts` is false
/// for a name that is also an everyday word in a text not about software
/// (the rule hints follow).
pub fn tools_in(text: &str) -> Vec<(usize, &'static str, bool)> {
    let toks = tokens(text);
    let hits = find(&toks);
    let unambiguous_tool = hits.iter().any(|(_, _, n)| !AMBIGUOUS.contains(n));
    let software = unambiguous_tool || toks.iter().any(|t| SOFTWARE.contains(&t.as_str()));
    hits.into_iter().map(|(c, _, n)| (c, n, software || !AMBIGUOUS.contains(&n))).collect()
}

/// Verbs in a request that memories usually put in other words: "ship it to
/// production" is a deploy. Only rewrites queries (the prompt hook's extra
/// clauses); memories are indexed as written.
#[rustfmt::skip]
const QUERY_SYNONYMS: &[(&str, &str)] = &[
    ("ship", "deploy"), ("roll out", "deploy"), ("push to production", "deploy to production"),
    ("push to prod", "deploy to production"), ("go live", "deploy to production"),
];

/// `query` with the first of `QUERY_SYNONYMS` it contains replaced (whole
/// words, any case), or None.
pub fn rewrite_query(query: &str) -> Option<String> {
    let lower = query.to_lowercase();
    if lower.len() != query.len() {
        return None;
    }
    let boundary = |i: usize| lower[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
    for (from, to) in QUERY_SYNONYMS {
        let mut at = 0;
        while let Some(i) = lower[at..].find(from).map(|i| i + at) {
            let end = i + from.len();
            if boundary(i) && lower[end..].chars().next().is_none_or(|c| !c.is_alphanumeric()) {
                return Some(format!("{}{to}{}", &query[..i], &query[end..]));
            }
            at = end;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_known_tools() {
        assert!(
            expand("User prefers pnpm over npm")
                .contains("npm and pnpm are each a JavaScript package manager that installs packages")
        );
        assert!(expand("The shop deploys to Fly.io from main").contains("Fly.io is a hosting platform"));
        assert!(expand("Errors go to Sentry.").contains("Sentry is an error tracking service"));
        assert!(expand("Written in C++ and built with CMake").contains("C++ is a programming language"));
    }

    #[test]
    fn hints_name_peers_but_not_other_spellings() {
        // A question often names a peer: "how do I install pip packages?"
        assert!(expand("Developer uses uv for Python environments").contains(", like pip and conda."));
        let next = expand("The storefront frontend is built with Remix");
        assert!(next.contains("like next.js and nuxt"), "{next}");
        assert!(same_tool("next.js", "nextjs") && same_tool("postgres", "postgresql"));
        assert!(!same_tool("pip", "conda"));
    }

    #[test]
    fn brief_hints_leave_out_peers() {
        let text = "Developer uses uv for Python environments";
        let brief = expand_brief(text);
        assert!(brief.starts_with(text) && brief.contains("uv is "), "{brief}");
        assert!(!brief.contains(", like "), "{brief}");
        let full = expand(text);
        assert!(full.contains(", like pip and conda.") && full.contains(", like typescript"), "{full}");
    }

    #[test]
    fn names_are_lowercase_runs_of_words() {
        // A name matches a run of `tokens`, so it must be one.
        for (_, names) in TABLE {
            for n in *names {
                assert_eq!(tokens(n).join(" "), *n, "{n}");
            }
        }
        for n in AMBIGUOUS {
            assert!(names().at.contains_key(n), "{n} is in no table");
        }
    }

    /// The original scan over the whole table, kept as the reference.
    fn expand_by_scan(text: &str) -> String {
        let toks = tokens(text);
        let joined = format!(" {} ", toks.join(" "));
        let mut hits = Vec::new();
        for (c, (_, names)) in TABLE.iter().enumerate() {
            for (p, n) in names.iter().enumerate() {
                if joined.contains(&format!(" {n} ")) {
                    hits.push((c, p, *n));
                }
            }
        }
        with_values(render(text, &toks, hits, PEERS), text)
    }

    #[test]
    fn same_hints_as_a_full_scan() {
        let mut texts: Vec<String> = Vec::new();
        for f in ["eval/dataset.json", "eval/heldout_dataset.json"] {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
            for m in v["memories"].as_array().unwrap() {
                texts.push(m["text"].as_str().unwrap().to_string());
            }
            for q in v["queries"].as_array().unwrap() {
                texts.push(q["q"].as_str().unwrap().to_string());
            }
        }
        if let Ok(extra) = std::env::var("HIPPO_GLOSSARY_CHECK") {
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(extra).unwrap()).unwrap();
            for m in v["memories"].as_array().unwrap() {
                texts.push(m["text"].as_str().unwrap().to_string());
            }
        }
        texts.push(
            "Deployed with Visual Studio Code and GitHub Actions on Google Cloud, plus go modules".into(),
        );
        let mut hinted = 0;
        for t in &texts {
            let e = expand(t);
            assert_eq!(e, expand_by_scan(t), "{t}");
            hinted += usize::from(e != *t);
        }
        assert!(hinted > 50, "{hinted}");
    }

    /// Asked of every word of every memory when an index is built: as quick as a
    /// look into a map. Going through the table made that most of a first search
    /// in a large store.
    #[test]
    fn a_tool_is_looked_up_not_searched_for() {
        for (_, ns) in TABLE {
            ns.iter().for_each(|n| assert_eq!(is_tool(n), !AMBIGUOUS.contains(n), "{n}"));
        }
        let words: Vec<String> = (0..20_000).map(|i| format!("w{i:05}")).collect();
        let map: std::collections::HashSet<&str> = names().at.keys().copied().collect();
        // Both in this process, so that a slow or busy machine slows both.
        let time = |f: &dyn Fn(&str) -> bool| {
            let t = std::time::Instant::now();
            assert_eq!(words.iter().filter(|w| f(std::hint::black_box(w))).count(), 0);
            t.elapsed()
        };
        let best = |f: &dyn Fn(&str) -> bool| (0..5).map(|_| time(f)).min().unwrap_or_default();
        let (looked, map) = (best(&is_tool), best(&|w| map.contains(w)));
        assert!(looked < map * 8, "{looked:?} against {map:?} for a map");
    }

    #[test]
    fn leaves_other_text_alone() {
        assert_eq!(expand("We decided to ship on Fridays"), "We decided to ship on Fridays");
        assert_eq!(expand("Take a rest after lunch"), "Take a rest after lunch");
        assert_eq!(expand("The bash party is at Kim's"), "The bash party is at Kim's");
        assert_eq!(expand("Had a gin and tonic in Rust Valley"), "Had a gin and tonic in Rust Valley");
    }

    #[test]
    fn everyday_words_count_in_a_software_context() {
        assert!(
            expand("The API is written in Rust with Gin-style handlers")
                .contains("Rust is a programming language")
        );
        assert!(expand("The worker uses Celery with Redis").contains("Celery is a message queue"));
        assert!(
            expand("Our REST API is documented with OpenAPI")
                .contains("REST and OpenAPI are each an API style")
        );
        assert!(!expand("We are the same age").contains("encryption"));
        // "App", "test" and "uses" are everyday words in chat: not enough.
        let chat = "I got my blood test results, so I want to make changes; any meal planning app?";
        assert_eq!(expand(chat), chat);
    }

    #[test]
    fn query_synonyms_replace_whole_words() {
        assert_eq!(
            rewrite_query("Ship the current version to production.").unwrap(),
            "deploy the current version to production."
        );
        assert_eq!(rewrite_query("can we roll out v2?").unwrap(), "can we deploy v2?");
        assert_eq!(rewrite_query("add shipping_cost to shipping.py"), None);
        assert_eq!(rewrite_query("fix the friendship graph"), None);
    }
}
