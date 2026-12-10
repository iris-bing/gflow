# Upstream Policy

1. Fetch upstream tags and review release provenance before changing the
   maintenance branches.
2. Prefer an existing upstream fix over a local rewrite.
3. Keep upstream history visible when cherry-picking or adapting a fix.
4. Reproduce the failure, identify the smallest affected path, and run the
   relevant upstream and local regression tests.
5. Do not force-push, rewrite upstream history, or submit upstream PRs
   automatically.
6. Record conflicts and any adaptation in the R01 report.

