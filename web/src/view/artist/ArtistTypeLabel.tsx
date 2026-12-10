import { useLingui } from "@lingui/solid/macro"

import { ARTIST_TYPE_LABELS } from "~/domain/artist/constants"
import type { ArtistListItem } from "~/hey-api"

export function ArtistTypeLabel(props: {
	value: ArtistListItem["artist_type"]
}) {
	const { t } = useLingui()

	return <>{t(ARTIST_TYPE_LABELS[props.value])}</>
}
