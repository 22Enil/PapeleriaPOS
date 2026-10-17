export function renderUserInfo(username: string) {

    return `

        <div class="user-info">

            <div class="user-icon">
                <i class="bi bi-person-circle"></i>
            </div>

            <div class="user-details">

                <div class="user-name">
                    ${username}
                </div>

            </div>

        </div>

    `;
}
