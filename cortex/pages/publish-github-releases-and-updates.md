---
type: method
status: developing
updated: 2026-12-17
aliases: [releasing a plugin, plugin updates, updates.github, GitHub release, release CI, sha256 digest]
---
# Releasing on GitHub and updating installed plugins

## In short
The update route the vendor reference describes is GitHub releases; the cortex holds no claim about any other. A plugin names its repository in `"updates": {"github": "owner/repo"}`; the host offers the latest **stable** release whose tag is a version newer than the installed `version` and which has an asset named `<id>.zip` or `<id>-<version>.zip` with a SHA-256 digest listed by GitHub, and it verifies the download against that digest. The same kind of release is what `plugin.install` accepts from a GitHub URL. This rests on the vendor's reference and book at 7830a1cc (v0.66.0), which agree; of the community plugins, only the template's CI is shown to publish GitHub releases ([[claims/community-patterns#template-ci-check-test-release]]); Teardrop's manifest declares `updates.github` and its README sends users to install from the repository ([[claims/package-publish#install-from-github-url]]), and Gridfinity's manifest declares the field, with nothing shown of what the host does with it ([[claims/package-publish#manifest-updates-from-github]]). Nobody in the cortex has watched an update be offered.

## What the host requires
From the reference ([[claims/package-publish#updates-from-github]]):
- a **stable** release (not a pre-release or draft, as the word is read here);
- a tag that is a version, `v1.1.0` or `1.1.0`, newer than the installed `version`; both must be `major.minor.patch`;
- an asset named `<id>.zip` or `<id>-<version>.zip` in that repository's releases, with a SHA-256 digest that GitHub lists.

The book's procedure says the same from the author's side: set `updates.github`, bump `version`, tag to match (e.g. `v0.2.0`), publish a stable release with the checked archive under one of the two names ([[claims/package-publish#github-release-update-flow]]), and check that GitHub lists a SHA-256 digest for the asset, because SolidCraft verifies downloads with it ([[claims/package-publish#release-asset-sha256-digest]]). When GitHub lists that digest is not explained in any source here.

Installing from a GitHub URL asks for the same shape: a stable, versioned release with **exactly one** plugin zip among its files, and the digest ([[claims/package-publish#github-release-install]]). So a release should carry one plugin zip and nothing that looks like a second one. Teardrop's README sends users this way ([[claims/package-publish#install-from-github-url]]), and Gridfinity's manifest names its repository too ([[claims/package-publish#manifest-updates-from-github]]).

The `updates` field is itself a manifest field with a version floor: SolidCraft before 0.49 refuses a manifest that sets it ([[claims/package-publish#updates-from-github]]). See [[pages/publish-host-version-gates]].

## Tag and version: where the sources differ
The reference compares the **tag** with the **installed** version. It does not say, in what the cortex holds, that the tag must equal the `version` inside the zip being offered. The template's author states a stricter rule: a release is offered only when its tag is the plugin's version (as `v<version>`) and it comes from the repository `updates.github` names ([[claims/package-publish#github-release-updates-need-matching-tag-and-repo]]), and the template's CI refuses to release otherwise ([[claims/community-patterns#template-ci-check-test-release]]). The basis of that claim notes the `v` prefix may be the template's convention, not the host's; the reference allows a tag without it.

What follows for a skill (reasoning): keeping tag, manifest `version` and asset name in step costs nothing and satisfies both readings, so a release job should enforce it as the template's does. Whether the host itself checks the zip's manifest version against the tag is open: [[questions/publish-release-tag-vs-manifest-version]].

## A release pipeline
The book recommends CI that builds against the WIT of the supported SolidCraft version, with a matching `solidcraft-cli`, and runs `plugin check` and `plugin test --require-cases` on the package folder before making the archive ([[claims/package-publish#ci-check-and-test-require-cases]]). The template implements it: on a `v*` tag it checks the tag against `plugin.json` and `updates.github` against the repository, then publishes `<id>.zip` as a release ([[claims/community-patterns#template-ci-check-test-release]]). Teardrop and Gridfinity name their assets `<id>-<version>.zip` instead ([[claims/package-publish#release-zip-top-level]], [[claims/package-publish#zip-with-top-folder-named-by-id]]); both names are allowed. Gridfinity derives the version for the asset name from `plugin.json` only ([[claims/package-publish#manifest-version-is-the-only-version]]).

## What an update does once offered
An update installs a new package, so it is reviewed and approved again: the approvals given replace the stored grants ([[claims/package-publish#approvals-replace-stored-grants]]), and the new content has a new hash ([[claims/package-publish#changed-package-must-be-reinstalled]]). A plugin with workspace panels needs a restart after updating ([[claims/package-publish#workspace-update-needs-restart]]). Details in [[pages/install-approval-and-grants]].

## Where it stops holding
The host's rules (stable release, version tag, asset names, digest) are stated in the docs at 7830a1cc (v0.66.0); the docs add only that hosts before 0.49 refuse the `updates` field ([[claims/package-publish#updates-from-github]]), not that these rules held unchanged from 0.49. The template's statements are written for 0.50-0.55, the community plugins for 0.53. How `min_host_version` interacts with update offers (whether an older host is offered a release whose floor it does not meet) is not stated in any claim: [[questions/publish-update-offer-host-version-gate]]; the gates themselves are on [[pages/publish-host-version-gates]].

## Open
- [[questions/publish-release-tag-vs-manifest-version]] — must the tag equal the packaged `version`, and is the `v` prefix optional?

## Related
- [[pages/package-layout-and-zip]] — what goes in the asset.
- [[pages/publish-solidcraft-workshop]] — the Workshop lists the same release asset as its package.
- [[pages/pattern-testable-layout-and-ci]] — the template's CI refuses a tag other than `v` + version before releasing, i.e. it enforces the stricter reading of the open tag question.
- [[pages/method-community-template]] — the release workflow it ships.
