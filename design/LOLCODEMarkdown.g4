grammar LOLCODEMarkdown;

lolcode : HAI comments head body KBYE EOF ;

comments
    : comment*
    ;

comment
    : OBTW text_seq TLDR
    ;

head
    : MAEK HEAD title MKAY
    |
    ;

title
    : GIMMEH TITLE text_seq OIC
    ;

body
    : inner_body*
    ;

inner_body
    : paragraph
    | comment
    | bold
    | italics
    | list_block
    | link
    | newline_tag
    | variable_define
    | variable_use
    | text_seq
    ;

paragraph
    : MAEK PARAGRAF variable_define? inner_paragraph MKAY
    ;

inner_paragraph
    : inner_text*
    ;

inner_text
    : variable_use
    | bold
    | italics
    | list_block
    | link
    | newline_tag
    | text_seq
    ;

bold
    : GIMMEH BOLD text_seq OIC
    ;

italics
    : GIMMEH ITALICS text_seq OIC
    ;

list_block
    : MAEK LIST list_items MKAY
    ;

list_items
    : list_item+
    ;

list_item
    : GIMMEH ITEM inner_list OIC
    ;

inner_list
    : bold
    | italics
    | link
    | text_seq
    | variable_use
    ;

link
    : GIMMEH LINX ADDRESS OIC
    ;

newline_tag
    : GIMMEH NEWLINE
    ;

variable_define
    : IHAZ VARNAME ITIZ text_seq MKAY
    ;

variable_use
    : LEMMESEE VARNAME OIC
    ;

text_seq
    : (TEXT | VARNAME)+
    ;

HAI       : '#HAI' ;
KBYE      : '#KBYE' ;
OBTW      : '#OBTW' ;
TLDR      : '#TLDR' ;
MAEK      : '#MAEK' ;
OIC       : '#OIC' ;
GIMMEH    : '#GIMMEH' ;
MKAY      : '#MKAY' ;
HEAD      : 'HEAD' ;
TITLE     : 'TITLE' ;
PARAGRAF  : 'PARAGRAF' ;
BOLD      : 'BOLD' ;
ITALICS   : 'ITALICS' ;
LIST      : 'LIST' ;
ITEM      : 'ITEM' ;
NEWLINE   : 'NEWLINE' ;
LINX      : 'LINX' ;
IHAZ      : '#IHAZ' ;
ITIZ      : '#ITIZ' ;
LEMMESEE  : '#LEMMESEE' ;

VARNAME   : [A-Za-z][A-Za-z0-9_]* ;
ADDRESS   : ('http://' | 'https://') [A-Za-z0-9:/.?&=_#%-]+ ;
TEXT      : [A-Za-z0-9,.':?!%/-]+ ;
WS        : [ \t\r\n]+ -> skip ;