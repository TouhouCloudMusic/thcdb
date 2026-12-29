import type {
	CorrectionEditData,
	CorrectionEditReferences,
	UserProfile,
} from "~/hey-api"

export const editorUser: UserProfile = {
	id: 8,
	name: "Aya",
	permissions: [],
	roles: [],
	last_login: "2025-01-01T00:00:00Z",
	stats: { edit_count: 0, vote_count: 0 },
}

export function foundReference<T extends { id: number }>(reference: T) {
	return { ...reference, kind: "Resolved" as const }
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

export function mockBaselineEdit(
	baseline_snapshot: CorrectionEditData["baseline_snapshot"],
	references?: Partial<CorrectionEditReferences>,
) {
	return {
		kind: "New" as const,
		baseline_snapshot,
		references: mockEditorReferences(references),
	}
}

export function mockCorrectionEdit(
	initial: object,
	references?: Partial<CorrectionEditReferences>,
) {
	return { ...mockBaselineEdit({}, references), description: "", initial }
}
