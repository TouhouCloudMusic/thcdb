import { QueryClient } from "@tanstack/solid-query"

import type { Language } from "~/hey-api"
import { languageListQueryOptions } from "~/state/language"

import { createReferenceLoader } from "../references"

export function mockEditorReferences(languages: Language[] = []) {
	const client = new QueryClient()
	client.setQueryData(languageListQueryOptions().queryKey, {
		status: "Ok",
		data: languages,
	})
	return createReferenceLoader(client)
}

export function mockCorrectionEdit(basis: object) {
	return {
		kind: "New" as const,
		baseline_snapshot: {},
		description: "",
		basis,
	}
}
