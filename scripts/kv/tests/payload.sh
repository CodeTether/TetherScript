#!/usr/bin/env bash
# Credential-shaped fixtures only; these strings are not real secrets.
set -eu
case "$1" in
    provider|openai)
        printf '%s' '{"api_key":"fixture-key-never-real","base_url":"https://fixture.invalid/v1","headers":{"x-test":"fixture-header-never-real"},"custom_option":42}' ;;
    openai-codex)
        printf '%s' '{"api_key":"fixture-codex-key-never-real","access_token":"fixture-ignored-oauth-token","base_url":"https://fixture.invalid/v1"}' ;;
    chatgpt)
        printf '%s' '{"access_token":"fixture-access-never-real","refresh_token":"fixture-refresh-never-real","expires_at":4102444800,"id_token":"fixture-id-never-real","chatgpt_account_id":"fixture-account-never-real","headers":{"version":"fixture-version"}}' ;;
    bedrock)
        printf '%s' '{"aws_access_key_id":"fixture-aws-never-real","aws_secret_access_key":"fixture-aws-secret-never-real","region":"fixture-region"}' ;;
    broken)
        printf '%s' '{"base_url":"https://fixture.invalid"}' ;;
    unreadable)
        echo fixture-secret-must-not-leak >&2; exit 57 ;;
    *) echo 'unexpected provider fixture path' >&2; exit 58 ;;
esac
