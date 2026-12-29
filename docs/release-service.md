# Litscast on the Anomaly release service

GitHub is the release gate. The [Release workflow](../.github/workflows/release.yml)
builds the packages and prepares a draft. Publishing that draft ships the
update to users. The separate [Publish to Anomaly workflow](../.github/workflows/publish-release.yml)
mirrors the latest public stable release to `litscast/desktop/stable`.
Creating a tag or draft does not update the mirror.

## Enable the mirror

1. Deploy the `litscast` registry entry in `anomalyco/release`. It must
   authorize the `anomalyco/litscast` repository and owner IDs, the
   `.github/workflows/publish-release.yml` workflow, the `release`
   environment, and `refs/tags/v*` and `refs/heads/main`. The publisher
   exchanges GitHub OIDC for a short-lived grant. There is no shared
   publishing key.
2. Land the publisher on `main` before tagging. To mirror a release that
   predates the workflow, or retry a failed mirror, run **Publish to
   Anomaly** from `main` and approve the `release` environment. There is
   no version input: a retry always resolves the latest stable release.
3. Check [the app index](https://anoma.ly/release/litscast/index.json) and
   [the stable manifest](https://anoma.ly/release/litscast/desktop/stable.json).
   Match `release.version`, the GitHub release link and target digests to
   the published assets. These URLs need a deployed registry entry and a
   successful first publication.

The workflow pins GitHub's SHA-256 for every installer before publishing. A Windows release also needs the `windows-x64` setup executable. The pinned official client verifies the downloads after publication. The channel links use `https://anoma.ly/release/litscast/desktop/stable/<target>`.

## Desktop updates

The mirror distributes installers. Reusing the old repository name would break that redirect. Desktop clients do not yet poll the service for usage analytics.