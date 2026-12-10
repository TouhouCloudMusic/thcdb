import { useLingui } from "@lingui/solid/macro"
import type { UserRoleEnum } from "@thc/api"

import type { AppColor } from "~/component"
import { Badge } from "~/component/atomic/Badge"
import { USER_ROLE_LABELS } from "~/domain/user/constants"

type Props = {
	role: UserRoleEnum
}

const ROLE_BADGE_COLOR = {
	Admin: "Reimu",
	Moderator: "Marisa",
	User: "Slate",
} satisfies Record<UserRoleEnum, AppColor>

export function RoleBadge(props: Props) {
	const { t } = useLingui()
	return (
		<Badge color={ROLE_BADGE_COLOR[props.role]}>
			{t(USER_ROLE_LABELS[props.role])}
		</Badge>
	)
}
