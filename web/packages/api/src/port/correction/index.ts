import { FetchClient } from "../../http"
import type { Opt } from "../../shared"
import { adaptApiResultMessage } from "../../shared"

export async function deleteComment(options: Opt<"delete_comment">) {
	const res = await FetchClient.DELETE("/comment/{id}", {
		params: { path: options.path },
	})

	return adaptApiResultMessage(res)
}
