var modules = requireAll(function () {
    function req() { }
    req.keys = function () {
        return [];
    };
    req.resolve = function () { };
    req.id = 0;
    return req;
}());
