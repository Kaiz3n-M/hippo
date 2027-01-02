"""200 everyday prompts, held out, written before any score was looked at by the same agent: not blind."""

ORDINARY = """add a health endpoint
why is the build so slow today
can you look at the stack trace I pasted above
rename getUser to fetchUser everywhere
write a function that parses the date header
what does this regex do
the checkout page is blank on safari
add pagination to the orders list
how do I run only one test
refactor the retry logic into its own module
is there a race condition in the worker
bump the version to 2.4.0
summarise what you changed
add an index on created_at
the upload fails for files over 10MB
can we cache the exchange rates
make the error message clearer
where is the session cookie set
convert this callback code to async await
add a --dry-run flag to the sync command
the CI job times out on the e2e stage
look into the memory leak in the consumer
draft the release notes
what's the difference between these two queries
add input validation to the signup form
remove the dead code in utils
why do we get a CORS error on the dashboard
write a migration for the new status column
can you profile the import script
the dark mode toggle does nothing
add a unit test for the discount calculation
extract the SQL into a repository class
how is the token refreshed
make the sidebar collapsible
fix the typo in the footer
the webhook is delivered twice sometimes
add structured logging to the payment flow
check whether we still use the old endpoint
split this component into header and body
what happens if the queue is down
add a loading spinner while the report generates
the search ignores accented characters
update the Dockerfile to a slimmer base image
why does the test pass locally and fail in CI
add retry with backoff to the mail sender
can you explain the auth middleware
sort the invoices by due date
the export has duplicated rows
add a setting to disable notifications
move the constants into one place
how big is the bundle now
reduce the number of database calls on the home page
add type hints to the parser
the cron job didn't run last night
write a script to backfill the missing slugs
make the table responsive on mobile
what version of node are we on
delete the temporary debug output
add a confirmation dialog before archiving
the API returns 500 for an empty cart
review my last commit
can we use a materialized view here
add a health check to docker compose
the timezone is wrong in the weekly email
generate a client from the openapi spec
why is this query not using the index
add keyboard shortcuts to the editor
handle the case where the user has no avatar
set up a pre-commit hook
the progress bar jumps backwards
what would it take to support postgres 17
add a metric for failed logins
simplify this nested if
the PDF is cut off on the second page
add sorting to the admin grid
can you find who calls this function
make the CLI exit with a non-zero code on failure
the images are not lazy loading
add a dry run to the cleanup task
write the SQL to find orphaned records
why are there two config loaders
add tests for the edge cases you mentioned
the login redirect loops after logout
document the environment variables
add a feature flag for the new checkout
measure how long startup takes
the websocket disconnects after a minute
use a transaction for the order creation
what does the failing assertion say
add an option to export as JSON
the font looks different in production
clean up the merge conflict in router.ts
is this endpoint idempotent
add rate limiting to the password reset
show a friendly 404 page
the memory usage grows with every request
can you break down the bundle by package
add a column for last login
the filter resets when I change page
implement soft delete for projects
why is the cache never hit
add a backoff to the polling loop
translate this error to something a user understands
the build warns about a circular import
create a seed script for local development
update the copyright year
add a test that covers the expired token path
can we parallelise the image processing
the toast stays on screen forever
add a readiness probe
log how many rows the job processed
the dropdown is hidden behind the modal
what is the slowest test
make the date picker start on Monday
add validation for negative quantities
the API docs are out of date for /orders
can you try the other approach
use the new price field in the invoice template
why does the linter complain here
add a timeout to the external call
the signup email goes to spam
show the total at the bottom of the table
make the retry count configurable
there is an off-by-one in the pagination
add an audit trail for role changes
how do we roll this back if it breaks
the chart is empty when there is one data point
return early when the list is empty
add a favicon
the tests are flaky around midnight
put a limit on the search results
can you reproduce the bug from the ticket
upgrade React to the latest minor
add a webhook signature check
the scroll position is lost on back navigation
write a short comment for the reviewer
is there anything else left to do
add compression to the responses
the sitemap is missing the new pages
factor out the duplicate validation code
give me three options for the cache design
the button is disabled even when the form is valid
add a CLI command to list users
why is the log file empty
handle network errors in the mobile client
add a sample request to the docs
the sum is off by a cent on some invoices
make the worker shut down gracefully
can you check the indexes on the events table
add a button to copy the API key
the locale is not picked up from the browser
trace where the null comes from
add a database backup script
move the banner above the header
what changed since yesterday
the session expires too early
add a count badge to the inbox tab
let's start with the failing migration
make the health check verify redis too
the avatar upload rotates photos
rewrite the onboarding copy
add a test for the CSV import
the job queue is backing up
can you show the generated SQL
remove the feature flag for the old dashboard
add an empty state to the reports page
the redirect drops the query string
use environment specific settings for the mailer
compare the two implementations
add a max length to the description field
the total is wrong after removing an item
set the cache headers for static files
find out why the disk filled up
add a manual trigger to the workflow
the modal can't be closed with escape
list the endpoints that lack tests
make the migration reversible
add a link to the changelog in the help menu
the heatmap colors are unreadable
what is still using the legacy client
add a check for duplicate emails
trim whitespace from the search input
the deploy succeeded but the old code is still served
thanks, that works
looks good, carry on
yes do it
hmm, not sure about that, what do you think
ok and now the admin side
add a test for the migration step
why did npm install pull a new lockfile
regenerate the client, the schema changed
run the migrations on my local database
add the Italian error text for the new form
where do we read the vault token
the linter fails on the new module
add a route for exporting invoices
convert the price to a string for the label
is the trunk build green
add a flag for the beta search
format the file I just changed""".splitlines()
