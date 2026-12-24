import type { CorrectionEditReferences, UserProfile } from "~/hey-api"

export const editorUser: UserProfile = {
	id: 8,
	name: "Aya",
	permissions: [],
	roles: [],
	last_login: "2025-01-01T00:00:00Z",
	stats: { edit_count: 0, vote_count: 0 },
}

export function mockEditorReferences(
	references: Partial<CorrectionEditReferences> = {},
): CorrectionEditReferences {
	return {
		artists: [],
		roles: [],
		events: [],
		labels: [],
		tags: [],
		songs: [],
		languages: [],
		...references,
	}
}

export function mockCorrectionEdit(
	initial: object,
	references?: Partial<CorrectionEditReferences>,
) {
	return {
		kind: "New" as const,
		baseline_snapshot: {},
		description: "",
		initial,
		references: mockEditorReferences(references),
	}
}
