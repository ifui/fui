//! 内置语言文本：英文、简体中文、繁体中文、日文与韩文。

use super::Locale;

impl Locale {
    /// Returns English text (default).
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    ///
    /// assert_eq!(Locale::en().ok, "OK");
    /// assert_eq!(Locale::default(), Locale::en());
    /// ```
    pub const fn en() -> Locale {
        Locale {
            ok: "OK",
            cancel: "Cancel",
            cut: "Cut",
            copy: "Copy",
            paste: "Paste",
            select_all: "Select All",
            decrease: "Decrease",
            increase: "Increase",
            clear: "Clear",
            close: "Close",
            show_password: "Show password",
            hide_password: "Hide password",
            search: "Search…",
            no_results: "No results",
            create: "Create “{text}”",
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
            weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
            month_heading: "{month} {year}",
            week_starts_on_sunday: true,
            previous_month: "Previous month",
            next_month: "Next month",
            twelve_hour_clock: true,
            day_period_first: false,
            am: "AM",
            pm: "PM",
            hour: "Hour",
            minute: "Minute",
            day_period: "AM/PM",
            pagination: "Pagination",
            previous_page: "Previous page",
            next_page: "Next page",
            page: "Page {page}",
            current_page: "Page {page}, current",
            breadcrumb: "Breadcrumb",
            steps: "Steps",
            step_done: "{step}, done",
            step_failed: "{step}, failed",
            pick_date: "Pick a date",
            pick_date_range: "Pick a date range",
            minimum: "Minimum",
            maximum: "Maximum",
            saturation_brightness: "Saturation and brightness",
            hue: "Hue",
            opacity: "Opacity",
            open_file: "Open File",
            open_folder: "Open Folder",
            save_file: "Save File",
        }
    }

    /// Returns Simplified Chinese text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    ///
    /// assert_eq!(Locale::zh_cn().select_all, "全选");
    /// ```
    pub const fn zh_cn() -> Locale {
        Locale {
            ok: "确定",
            cancel: "取消",
            cut: "剪切",
            copy: "拷贝",
            paste: "粘贴",
            select_all: "全选",
            decrease: "减少",
            increase: "增加",
            clear: "清除",
            close: "关闭",
            show_password: "显示密码",
            hide_password: "隐藏密码",
            search: "搜索…",
            no_results: "没有匹配的选项",
            create: "创建“{text}”",
            months: [
                "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                "12月",
            ],
            weekdays: ["一", "二", "三", "四", "五", "六", "日"],
            month_heading: "{year}年{month}",
            week_starts_on_sunday: false,
            previous_month: "上个月",
            next_month: "下个月",
            twelve_hour_clock: false,
            day_period_first: true,
            am: "上午",
            pm: "下午",
            hour: "小时",
            minute: "分钟",
            day_period: "上午/下午",
            pagination: "分页",
            previous_page: "上一页",
            next_page: "下一页",
            page: "第 {page} 页",
            current_page: "第 {page} 页，当前页",
            breadcrumb: "面包屑导航",
            steps: "步骤",
            step_done: "{step}，已完成",
            step_failed: "{step}，失败",
            pick_date: "选择日期",
            pick_date_range: "选择日期范围",
            minimum: "最小值",
            maximum: "最大值",
            saturation_brightness: "饱和度和亮度",
            hue: "色相",
            opacity: "不透明度",
            open_file: "打开文件",
            open_folder: "打开文件夹",
            save_file: "保存文件",
        }
    }
}

impl Locale {
    /// Returns Traditional Chinese text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    ///
    /// assert_eq!(Locale::zh_tw().select_all, "全選");
    /// ```
    pub const fn zh_tw() -> Locale {
        Locale {
            ok: "確定",
            cancel: "取消",
            cut: "剪下",
            copy: "拷貝",
            paste: "貼上",
            select_all: "全選",
            decrease: "減少",
            increase: "增加",
            clear: "清除",
            close: "關閉",
            show_password: "顯示密碼",
            hide_password: "隱藏密碼",
            search: "搜尋…",
            no_results: "沒有符合的選項",
            create: "建立「{text}」",
            months: [
                "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                "12月",
            ],
            weekdays: ["一", "二", "三", "四", "五", "六", "日"],
            month_heading: "{year}年{month}",
            week_starts_on_sunday: true,
            previous_month: "上個月",
            next_month: "下個月",
            twelve_hour_clock: true,
            day_period_first: true,
            am: "上午",
            pm: "下午",
            hour: "小時",
            minute: "分鐘",
            day_period: "上午/下午",
            pagination: "分頁",
            previous_page: "上一頁",
            next_page: "下一頁",
            page: "第 {page} 頁",
            current_page: "第 {page} 頁，目前頁",
            breadcrumb: "麵包屑導覽",
            steps: "步驟",
            step_done: "{step}，已完成",
            step_failed: "{step}，失敗",
            pick_date: "選擇日期",
            pick_date_range: "選擇日期範圍",
            minimum: "最小值",
            maximum: "最大值",
            saturation_brightness: "飽和度與亮度",
            hue: "色相",
            opacity: "不透明度",
            open_file: "開啟檔案",
            open_folder: "開啟資料夾",
            save_file: "儲存檔案",
        }
    }

    /// Returns Japanese text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    ///
    /// assert_eq!(Locale::ja().cancel, "キャンセル");
    /// ```
    pub const fn ja() -> Locale {
        Locale {
            ok: "OK",
            cancel: "キャンセル",
            cut: "カット",
            copy: "コピー",
            paste: "ペースト",
            select_all: "すべてを選択",
            decrease: "減らす",
            increase: "増やす",
            clear: "消去",
            close: "閉じる",
            show_password: "パスワードを表示",
            hide_password: "パスワードを隠す",
            search: "検索…",
            no_results: "一致する項目はありません",
            create: "「{text}」を作成",
            months: [
                "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                "12月",
            ],
            weekdays: ["月", "火", "水", "木", "金", "土", "日"],
            month_heading: "{year}年{month}",
            week_starts_on_sunday: true,
            previous_month: "前の月",
            next_month: "次の月",
            twelve_hour_clock: false,
            day_period_first: true,
            am: "午前",
            pm: "午後",
            hour: "時",
            minute: "分",
            day_period: "午前/午後",
            pagination: "ページネーション",
            previous_page: "前のページ",
            next_page: "次のページ",
            page: "{page} ページ",
            current_page: "{page} ページ（現在）",
            breadcrumb: "パンくずリスト",
            steps: "ステップ",
            step_done: "{step}（完了）",
            step_failed: "{step}（失敗）",
            pick_date: "日付を選択",
            pick_date_range: "期間を選択",
            minimum: "最小値",
            maximum: "最大値",
            saturation_brightness: "彩度と明度",
            hue: "色相",
            opacity: "不透明度",
            open_file: "ファイルを開く",
            open_folder: "フォルダを開く",
            save_file: "ファイルを保存",
        }
    }

    /// Returns Korean text.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui::Locale;
    ///
    /// assert_eq!(Locale::ko().cancel, "취소");
    /// ```
    pub const fn ko() -> Locale {
        Locale {
            ok: "확인",
            cancel: "취소",
            cut: "오려두기",
            copy: "복사하기",
            paste: "붙여넣기",
            select_all: "모두 선택",
            decrease: "줄이기",
            increase: "늘리기",
            clear: "지우기",
            close: "닫기",
            show_password: "암호 보기",
            hide_password: "암호 숨기기",
            search: "검색…",
            no_results: "일치하는 항목 없음",
            create: "“{text}” 만들기",
            months: [
                "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월",
                "12월",
            ],
            weekdays: ["월", "화", "수", "목", "금", "토", "일"],
            month_heading: "{year}년 {month}",
            week_starts_on_sunday: true,
            previous_month: "이전 달",
            next_month: "다음 달",
            twelve_hour_clock: true,
            day_period_first: true,
            am: "오전",
            pm: "오후",
            hour: "시",
            minute: "분",
            day_period: "오전/오후",
            pagination: "페이지네이션",
            previous_page: "이전 페이지",
            next_page: "다음 페이지",
            page: "{page} 페이지",
            current_page: "{page} 페이지(현재)",
            breadcrumb: "이동 경로",
            steps: "단계",
            step_done: "{step}(완료)",
            step_failed: "{step}(실패)",
            pick_date: "날짜 선택",
            pick_date_range: "기간 선택",
            minimum: "최솟값",
            maximum: "최댓값",
            saturation_brightness: "채도 및 밝기",
            hue: "색상",
            opacity: "불투명도",
            open_file: "파일 열기",
            open_folder: "폴더 열기",
            save_file: "파일 저장",
        }
    }
}
